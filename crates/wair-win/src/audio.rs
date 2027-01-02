//! A pair's Windows audio (the helper DLL's `wpn_audio_is_default_output`, `wpn_bt_connect_audio`,
//! `wpn_bt_disconnect_audio` and `wpn_bt_disconnect_handsfree`): whether it is the default output,
//! and the Bluetooth audio driver's one-shot connect and disconnect. A pair's audio endpoints
//! share the container ID of its `BTHENUM\DEV_<address>` devnode.

use std::io;
use std::ptr;

use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_ContainerId;
use windows::Win32::Foundation::{ERROR_NOT_FOUND, PROPERTYKEY};
use windows::Win32::Media::Audio::{
    AUDCLNT_E_UNSUPPORTED_FORMAT, AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_SHAREMODE_SHARED, AudioSessionStateActive, DEVICE_STATE, DEVICE_STATE_ACTIVE,
    DEVICE_STATE_UNPLUGGED, ERole, IAudioClient, IAudioSessionManager2, IDeviceTopology, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX,
    eAll, eCapture, eConsole, eRender,
};
use windows::Win32::Media::KernelStreaming::{
    IKsControl, KSIDENTIFIER, KSIDENTIFIER_0_0, KSPROPERTY_BTAUDIO, KSPROPERTY_ONESHOT_DISCONNECT, KSPROPERTY_ONESHOT_RECONNECT,
    KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Variant::VT_CLSID;
use windows::core::{GUID, HRESULT, HSTRING, PCWSTR, interface};

use crate::{bluetooth, com, wide};

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    com::ensure_mta()?;
    // SAFETY: a plain activation.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

/// Resolve the current default output each time, including after a Bluetooth handoff.
pub fn master_volume(percent: Option<i32>) -> windows::core::Result<i32> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    let devices = enumerator()?;
    // SAFETY: both interfaces stay alive for these calls. No event context is needed.
    unsafe {
        let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        if let Some(value) = percent {
            volume.SetMasterVolumeLevelScalar(value.clamp(0, 100) as f32 / 100.0, std::ptr::null())?;
        }
        Ok((volume.GetMasterVolumeLevelScalar()? * 100.0).round() as i32)
    }
}

/// Audio actually routed to the current multimedia output. No global volume changes.
#[derive(Clone, Default, Debug)]
pub struct Transfer {
    pub output: String,
    pub percent: Option<i32>,
    pub muted: bool,
    pub receiver_pids: Vec<u32>,
    pub airplay: bool,
    pub airplay_muted: bool,
    pub bluetooth: Vec<PhoneLevel>,
    pub bonjour: bool,
}

#[derive(Clone, Debug)]
pub struct PhoneLevel {
    pub name: String,
    pub muted: bool,
    pub gain: Option<(i32, i32)>,
}

/// Both bundled receivers and prior downloads may outlive the UI process.
pub fn receiver_paths() -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        paths.push(dir.join("uxplay").join("uxplay-windows.exe"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let dir = std::path::PathBuf::from(local).join("WPods").join("uxplay");
        paths.push(dir.join("2.0.0.1736").join("uxplay-windows.exe"));
        paths.push(dir.join("uxplay-windows.exe"));
    }
    paths
}

fn receiver_processes() -> Vec<(u32, u32, bool)> {
    use windows_sys::Win32::{Foundation::{CloseHandle, INVALID_HANDLE_VALUE}, System::Diagnostics::ToolHelp::*};
    let mut result = Vec::new();
    // SAFETY: a read-only snapshot with an initialized entry and a single close.
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE { return result; }
        let mut item: PROCESSENTRY32W = std::mem::zeroed();
        item.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(handle, &mut item);
        while ok != 0 {
            let end = item.szExeFile.iter().position(|c| *c == 0).unwrap_or(item.szExeFile.len());
            let name = String::from_utf16_lossy(&item.szExeFile[..end]);
            let beacon = name.eq_ignore_ascii_case("uxplay-bluetooth-beacon.exe");
            if beacon || name.eq_ignore_ascii_case("uxplay-windows.exe") {
                result.push((item.th32ProcessID, item.th32ParentProcessID, beacon));
            }
            ok = Process32NextW(handle, &mut item);
        }
        CloseHandle(handle);
    }
    result
}

fn receiver_handle(pid: u32, paths: &[std::path::PathBuf], stop: bool)
    -> Option<(std::os::windows::io::OwnedHandle, std::path::PathBuf)>
{
    use std::os::windows::{ffi::OsStringExt, io::FromRawHandle};
    use windows_sys::Win32::System::{RemoteDesktop::ProcessIdToSessionId, Threading::*};
    let current = crate::instance::session()?;
    let mut session = 0;
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | if stop { PROCESS_TERMINATE | PROCESS_SYNCHRONIZE } else { 0 };
    // SAFETY: keep this exact process open through path validation and termination.
    unsafe {
        let handle = OpenProcess(rights, 0, pid);
        if handle.is_null() { return None; }
        let owned = std::os::windows::io::OwnedHandle::from_raw_handle(handle);
        if ProcessIdToSessionId(pid, &mut session) == 0 || session != current { return None; }
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        if QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) == 0 { return None; }
        let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..len as usize]));
        let expected = paths.iter().find(|p| p.as_os_str().eq_ignore_ascii_case(path.as_os_str()))?;
        Some((owned, expected.clone()))
    }
}

pub fn receivers() -> Vec<u32> {
    let paths = receiver_paths();
    receiver_processes().into_iter().filter_map(|(pid, _, beacon)| {
        (!beacon && receiver_handle(pid, &paths, false).is_some()).then_some(pid)
    }).collect()
}

fn end_receiver(handle: std::os::windows::io::OwnedHandle) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Threading::{TerminateProcess, WaitForSingleObject};
    // SAFETY: the caller verified this handle's image, session, and access rights.
    unsafe {
        let raw = handle.as_raw_handle();
        WaitForSingleObject(raw, 0) == 0
            || (TerminateProcess(raw, 0) != 0 && WaitForSingleObject(raw, 1500) == 0)
    }
}

pub fn stop_receiver(pid: u32) -> bool {
    stop_verified_receiver(pid, &receiver_paths())
}

fn stop_verified_receiver(pid: u32, paths: &[std::path::PathBuf]) -> bool {
    let Some((process, path)) = receiver_handle(pid, paths, true) else { return false };
    let helper = [path.with_file_name("uxplay-bluetooth-beacon.exe")];
    let beacons: Vec<_> = receiver_processes().into_iter()
        .filter(|(_, parent, beacon)| *beacon && *parent == pid)
        .filter_map(|(child, _, _)| receiver_handle(child, &helper, true)).collect();
    if !end_receiver(process) { return false; }
    let mut ok = true;
    for (beacon, _) in beacons { ok &= end_receiver(beacon); }
    ok
}

fn friendly(device: &IMMDevice) -> Option<String> {
    use windows::Win32::{Devices::FunctionDiscovery::PKEY_Device_FriendlyName, System::Variant::VT_LPWSTR};
    // SAFETY: copy the name before releasing the owning variant.
    unsafe {
        let mut value = device.OpenPropertyStore(STGM_READ).ok()?.GetValue(&PKEY_Device_FriendlyName).ok()?;
        let inner = &value.Anonymous.Anonymous;
        let name = if inner.vt == VT_LPWSTR && !inner.Anonymous.pwszVal.is_null() {
            inner.Anonymous.pwszVal.to_string().ok()
        } else { None };
        let _ = PropVariantClear(&mut value);
        name
    }
}

fn audio_string(s: windows::core::Result<windows::core::PWSTR>) -> io::Result<String> {
    let s = s.map_err(other)?;
    if s.is_null() { return Err(io::Error::new(io::ErrorKind::InvalidData, "null audio string")); }
    // SAFETY: WASAPI returns a COM-allocated, terminated string.
    unsafe {
        let copy = s.to_string().map_err(io::Error::other);
        CoTaskMemFree(Some(s.0.cast()));
        copy
    }
}

fn phone_matches(label: &str, name: &str) -> bool {
    let label = label.to_lowercase();
    let name = name.trim().to_lowercase();
    if name.is_empty() { return false; }
    let Some(prefix) = label.trim_end_matches(')').strip_suffix(" a2dp snk") else { return false };
    prefix.strip_suffix(&name).is_some_and(|p| p.is_empty() || p.ends_with('(') || p.ends_with("- "))
}

fn capture_id(session: &str) -> Option<String> {
    let (_, id) = session.rsplit_once("%b")?;
    if id.len() != 38 || !id.starts_with('{') || !id.ends_with('}') { return None; }
    for (i,b) in id.as_bytes()[1..37].iter().enumerate() {
        if matches!(i, 8|13|18|23) { if *b != b'-' { return None; } }
        else if !b.is_ascii_hexdigit() { return None; }
    }
    Some(format!("{{0.0.1.00000000}}.{id}"))
}

fn inspect_transfer(names: &[String]) -> (Transfer, Vec<(String, windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume)>) {
    use windows::core::Interface;
    use windows::Win32::Media::Audio::{Endpoints::IAudioEndpointVolume, IAudioSessionControl2, ISimpleAudioVolume, eMultimedia};
    let mut info = Transfer { receiver_pids: receivers(), bonjour: crate::pipe::service_process_id("Bonjour Service").is_some(), ..Default::default() };
    let mut inputs = Vec::new();
    let Ok(devices) = enumerator() else { return (info, inputs) };
    // SAFETY: all COM handles remain on this initialized thread. Inspect only live sessions.
    unsafe {
        let Ok(out) = devices.GetDefaultAudioEndpoint(eRender, eMultimedia) else { return (info, inputs) };
        info.output = friendly(&out).unwrap_or_default();
        if let Ok(v) = out.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
            info.percent = v.GetMasterVolumeLevelScalar().ok().map(|v| (v*100.).round() as i32);
            info.muted = v.GetMute().is_ok_and(|v| v.as_bool()) || info.percent == Some(0);
        }
        let Ok(list) = out.Activate::<IAudioSessionManager2>(CLSCTX_ALL,None).and_then(|m| m.GetSessionEnumerator()) else { return (info, inputs) };
        for i in 0..list.GetCount().unwrap_or(0) {
            let Ok(s) = list.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
            if s.GetState().ok() != Some(AudioSessionStateActive) { continue; }
            let muted = s.cast::<ISimpleAudioVolume>().is_ok_and(|v|
                v.GetMute().is_ok_and(|b| b.as_bool()) || v.GetMasterVolume().ok() == Some(0.));
            if s.GetProcessId().is_ok_and(|id| info.receiver_pids.contains(&id)) {
                info.airplay = true;
                info.airplay_muted = muted;
                continue;
            }
            let Ok(label) = audio_string(s.GetDisplayName()) else { continue };
            let mut matched = names.iter().filter(|n| phone_matches(&label, n));
            let Some(name) = matched.next() else { continue };
            if matched.next().is_some() { continue; }
            let mut phone = PhoneLevel {name: name.clone(), muted, gain: None};
            // A2DP Sink endpoints can be hidden from normal capture enumeration. Only
            // enable gain when both the session and the exact capture endpoint agree.
            if let Some(id) = audio_string(s.GetSessionIdentifier()).ok().and_then(|s| capture_id(&s))
                && let Ok(input) = devices.GetDevice(PCWSTR(wide(&id).as_ptr()))
                && input.GetState().ok() == Some(DEVICE_STATE_ACTIVE)
                && friendly(&input).as_deref() == Some(&label)
                && let Ok(v) = input.Activate::<IAudioEndpointVolume>(CLSCTX_ALL,None)
            {
                phone.muted |= v.GetMute().is_ok_and(|b| b.as_bool());
                let (mut low,mut high,mut step) = (0.,0.,0.);
                if v.GetVolumeRange(&mut low,&mut high,&mut step).is_ok() && low <= 0. && high >= 0.
                    && let Ok(db) = v.GetMasterVolumeLevel() {
                    phone.gain = Some((db.round() as i32,high.floor().min(9.) as i32));
                    inputs.push((name.clone(),v));
                }
            }
            info.bluetooth.push(phone);
        }
    }
    (info,inputs)
}

pub fn transfer(names: &[String]) -> Transfer { inspect_transfer(names).0 }

/// Only invoked by an explicit gain button. No master, session mute or microphone writes.
pub fn set_phone_gain(names: &[String], name: &str, db: i32) -> bool {
    if !matches!(db, 0|3|6|9) { return false; }
    let (info, inputs) = inspect_transfer(names);
    let mut matches = inputs.iter().filter(|(n,_)| n == name);
    let Some((_,input)) = matches.next() else { return false };
    if matches.next().is_some() || !info.bluetooth.iter().any(|n| n.name == name && n.gain.is_some_and(|(_,max)| max >= db)) { return false; }
    // SAFETY: the live, positively identified input is kept until the write returns.
    unsafe { input.SetMasterVolumeLevel(db as f32, ptr::null()).is_ok() }
}

#[test]
fn stop_only_a_verified_receiver_and_allow_restart() {
    // Exercise process lifetime with a private copy of the test runner, never a real receiver.
    if std::env::var_os("WAIR_TEST_RECEIVER_CHILD").is_some() {
        std::thread::sleep(std::time::Duration::from_secs(10));
        return;
    }
    let dir = std::env::temp_dir().join(format!("wair-receiver-test-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let exe = dir.join("uxplay-windows.exe");
    std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
    for _ in 0..2 {
        let mut child = std::process::Command::new(&exe)
            .arg("stop_only_a_verified_receiver_and_allow_restart")
            .env("WAIR_TEST_RECEIVER_CHILD", "1")
            .stdout(std::process::Stdio::null()).spawn().unwrap();
        assert!(!receivers().contains(&child.id()));
        assert!(!stop_receiver(child.id()));
        assert!(child.try_wait().unwrap().is_none());
        assert!(stop_verified_receiver(child.id(), std::slice::from_ref(&exe)));
        child.wait().unwrap();
    }
    std::fs::remove_file(exe).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore = "requires a live Bluetooth audio source"]
fn inspect_active_transfer() {
    let name = std::env::var("TEST_BT_PHONE").unwrap();
    let route = transfer(&[name]);
    eprintln!("output={:?} receivers={} bonjour={} inputs={:?}", route.percent, route.receiver_pids.len(), route.bonjour, route.bluetooth.iter().map(|v| (v.muted,v.gain)).collect::<Vec<_>>());
    assert_eq!(route.bluetooth.len(), 1);
}

#[test]
fn phone_gain_requires_specific_sink_and_valid_capture_id() {
    assert!(phone_matches("麦克风 (2- My Phone A2DP SNK)", "my phone"));
    assert!(phone_matches("Microphone (Phone A2DP SNK)", "Phone"));
    assert!(!phone_matches("Headset (A2DP, Phone)", "Phone"));
    assert!(!phone_matches("Microphone (My Phone A2DP SNK)", "Phone"));
    assert!(capture_id("test%b{12345678-1234-1234-1234-123456789abc}").is_some());
    assert!(capture_id("test%b{123}").is_none());
    assert!(capture_id("test%b{12345678-1234-1234-1234-123456789ab!}").is_none());
}

fn other(e: windows::core::Error) -> io::Error { io::Error::other(e) }

fn container_of(endpoint: &IMMDevice) -> Option<GUID> {
    // SAFETY: COM calls on a live endpoint; the PROPVARIANT is cleared after reading it.
    unsafe {
        let store = endpoint.OpenPropertyStore(STGM_READ).ok()?;
        let mut value = store.GetValue(&PKEY_Device_ContainerId).ok()?;
        let inner = &value.Anonymous.Anonymous;
        let id = (inner.vt == VT_CLSID && !inner.Anonymous.puuid.is_null()).then(|| *inner.Anonymous.puuid);
        let _ = PropVariantClear(&mut value);
        id
    }
}

fn same(a: &GUID, b: &windows_sys::core::GUID) -> bool { a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteIssue { Remote, Missing }

fn remote_name(name: &str) -> bool {
    let s = name.trim().to_ascii_lowercase();
    ["remote audio", "远程音频", "遠端音訊"].iter().any(|n| {
        s == *n || s.ends_with(&format!("({n})")) || s.ends_with(&format!("（{n}）"))
    })
}

/// Read both roles since a player may use a different route from system sounds.
/// Only endpoint IDs go into diagnostics, never user-assigned display names.
pub fn output_route() -> io::Result<(Option<RouteIssue>, String)> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::eMultimedia;
    use windows::Win32::System::Variant::VT_LPWSTR;
    let devices = enumerator().map_err(other)?;
    let mut issue = None;
    let mut ids = String::new();
    for (role, tag) in [(eConsole, "console"), (eMultimedia, "media")] {
        // SAFETY: strings are copied while their COM storage is valid and freed below.
        unsafe {
            let endpoint = match devices.GetDefaultAudioEndpoint(eRender, role) {
                Ok(e) => e,
                Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => {
                    issue.get_or_insert(RouteIssue::Missing);
                    ids.push_str(&format!(" {tag}=none"));
                    continue;
                }
                Err(e) => return Err(other(e)),
            };
            if let Ok(id) = endpoint.GetId() {
                let text = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0.cast()));
                ids.push_str(&format!(" {tag}={text:?}"));
            }
            if let Ok(mut value) = endpoint.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_Device_FriendlyName)) {
                let inner = &value.Anonymous.Anonymous;
                if inner.vt == VT_LPWSTR && !inner.Anonymous.pwszVal.is_null()
                    && inner.Anonymous.pwszVal.to_string().is_ok_and(|n| remote_name(&n)) {
                    issue = Some(RouteIssue::Remote);
                }
                let _ = PropVariantClear(&mut value);
            }
        }
    }
    Ok((issue, ids))
}

#[test]
fn recognize_remote_outputs_without_flagging_local_bluetooth() {
    for name in ["远程音频", "Remote Audio", "Speakers (Remote Audio)", "喇叭（遠端音訊）"] {
        assert!(remote_name(name));
    }
    assert!(!remote_name("Headphones (AirPods Pro)"));
    assert!(!remote_name("Remote Audio Studio"));
}

/// The pair is Windows' default sound output.
pub fn is_default_output(address: u64) -> io::Result<bool> {
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM call on a live enumerator.
    let endpoint = match unsafe { devices.GetDefaultAudioEndpoint(eRender, eConsole) } {
        Ok(e) => e,
        Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => return Ok(false),
        Err(e) => return Err(other(e)),
    };
    let Some(container) = container_of(&endpoint) else { return Ok(false) };
    Ok(bluetooth::container_id(address).is_some_and(|c| same(&container, &c)))
}

/// Windows' undocumented IPolicyConfig. SetDefaultEndpoint follows ten methods in the vtable.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: windows::core::IUnknown {
    fn get_mix_format(&self, device: PCWSTR, format: *mut *mut WAVEFORMATEX) -> HRESULT;
    fn get_device_format(&self, device: PCWSTR, is_default: i32, format: *mut *mut WAVEFORMATEX) -> HRESULT;
    fn reset_device_format(&self, device: PCWSTR) -> HRESULT;
    fn set_device_format(&self, device: PCWSTR, endpoint: *const WAVEFORMATEX, mix: *const WAVEFORMATEX) -> HRESULT;
    fn get_processing_period(&self, device: PCWSTR, is_default: i32, period: *mut i64, min: *mut i64) -> HRESULT;
    fn set_processing_period(&self, device: PCWSTR, period: *const i64) -> HRESULT;
    fn get_share_mode(&self, device: PCWSTR, mode: *mut std::ffi::c_void) -> HRESULT;
    fn set_share_mode(&self, device: PCWSTR, mode: *const std::ffi::c_void) -> HRESULT;
    fn get_property_value(&self, device: PCWSTR, key: *const PROPERTYKEY, value: *mut PROPVARIANT) -> HRESULT;
    fn set_property_value(&self, device: PCWSTR, key: *const PROPERTYKEY, value: *const PROPVARIANT) -> HRESULT;
    fn set_default_endpoint(&self, device: PCWSTR, role: ERole) -> HRESULT;
}

/// `CPolicyConfigClient`, which exposes [`IPolicyConfig`].
const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// The default capture endpoint for `role`, as an endpoint ID; `None` without one.
pub(crate) fn default_input(role: ERole) -> io::Result<Option<String>> {
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM call on a live enumerator.
    let endpoint = match unsafe { devices.GetDefaultAudioEndpoint(eCapture, role) } {
        Ok(endpoint) => endpoint,
        Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => return Ok(None),
        Err(e) => return Err(other(e)),
    };
    // SAFETY: COM call on a live endpoint; the ID is copied before it is freed.
    audio_string(unsafe { endpoint.GetId() }).map(Some)
}

/// Makes `endpoint` Windows' default capture endpoint for `role`.
pub(crate) fn set_default_input(role: ERole, endpoint: &str) -> io::Result<()> {
    com::ensure_mta().map_err(other)?;
    let id = wide(endpoint);
    // SAFETY: plain COM activation; the device ID is NUL-terminated and read only during the call.
    unsafe {
        let policy: IPolicyConfig = CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL).map_err(other)?;
        policy.set_default_endpoint(PCWSTR(id.as_ptr()), role).ok().map_err(other)
    }
}

/// Whether the capture endpoint with this ID is present and active.
pub(crate) fn input_active(id: &str) -> io::Result<bool> {
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM calls on live objects.
    match unsafe { devices.GetDevice(&HSTRING::from(id)).and_then(|endpoint| endpoint.GetState()) } {
        Ok(state) => Ok(state == DEVICE_STATE_ACTIVE),
        Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => Ok(false),
        Err(e) => Err(other(e)),
    }
}

/// The service can keep the last pair's mic plugged in. Match the USB parent by serial,
/// since the audio interface of a composite device has its own Windows-generated ID.
pub(crate) fn virtual_mic_input(address: u64) -> io::Result<Option<String>> {
    use wair_ipc::mic;
    let instance = format!(r"{}\{}", mic::usb_device(), mic::serial_of(address));
    let Some(container) = bluetooth::device_container_id(&instance) else { return Ok(None) };
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM calls on live objects; the ID is copied before it is freed.
    unsafe {
        let endpoints = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).map_err(other)?;
        for i in 0..endpoints.GetCount().map_err(other)? {
            let endpoint = endpoints.Item(i).map_err(other)?;
            if container_of(&endpoint).is_some_and(|id| same(&id, &container)) {
                return audio_string(endpoint.GetId()).map(Some);
            }
        }
    }
    Ok(None)
}

/// Check the default playback endpoint itself, never another device's volume.
pub fn stereo_silent(address: u64) -> io::Result<bool> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    let Some(target) = bluetooth::container_guid(address).filter(|id| *id != GUID::zeroed()) else { return Ok(false) };
    let devices = enumerator().map_err(other)?;
    // SAFETY: both read-only calls use the same live endpoint we checked, even if the default changes.
    unsafe {
        let endpoint = match devices.GetDefaultAudioEndpoint(eRender, eConsole) {
            Ok(e) => e,
            Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => return Ok(false),
            Err(e) => return Err(other(e)),
        };
        if container_of(&endpoint) != Some(target) { return Ok(false); }
        let volume: IAudioEndpointVolume = endpoint.Activate(CLSCTX_ALL, None).map_err(other)?;
        let muted = volume.GetMute();
        if muted.as_ref().is_ok_and(|value| value.as_bool()) { return Ok(true); }
        let level = volume.GetMasterVolumeLevelScalar().map_err(other)?;
        Ok(level == 0.0 || muted.map_err(other)?.as_bool())
    }
}

/// Some app records from one of the pair's active microphone endpoints (its Hands-Free mic): an
/// audio session on it is active. The app's own capture of the virtual mic is not on these.
pub fn hands_free_mic_in_use(address: u64) -> io::Result<bool> { active_session(address, eCapture) }

/// Include playback and capture when deciding whether background recovery can run.
pub fn pair_audio_in_use(address: u64) -> io::Result<bool> { active_session(address, eAll) }

fn active_session(address: u64, flow: windows::Win32::Media::Audio::EDataFlow) -> io::Result<bool> {
    let container = bluetooth::container_id(address).ok_or_else(|| io::Error::other("Bluetooth container unavailable"))?;
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM calls on live objects.
    unsafe {
        let endpoints = devices.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE).map_err(other)?;
        for i in 0..endpoints.GetCount().map_err(other)? {
            let endpoint = endpoints.Item(i).map_err(other)?;
            if !container_of(&endpoint).is_some_and(|c| same(&c, &container)) {
                continue;
            }
            let manager = endpoint.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).map_err(other)?;
            let sessions = manager.GetSessionEnumerator().map_err(other)?;
            for j in 0..sessions.GetCount().map_err(other)? {
                if sessions.GetSession(j).and_then(|s| s.GetState()).map_err(other)? == AudioSessionStateActive {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Asks Windows to connect the pair's audio (A2DP and Hands-Free): pages it.
pub fn connect(address: u64) -> io::Result<()> { one_shot(address, KSPROPERTY_ONESHOT_RECONNECT, false) }

/// Asks Windows to drop the pair's audio link.
pub fn disconnect(address: u64) -> io::Result<()> { one_shot(address, KSPROPERTY_ONESHOT_DISCONNECT, false) }

/// Drops only the pair's Hands-Free link (A2DP stays): turning Hands-Free off while it is in use
/// would leave the A2DP stream paused for good.
pub fn disconnect_hands_free(address: u64) -> io::Result<()> { one_shot(address, KSPROPERTY_ONESHOT_DISCONNECT, true) }

fn filter_of(endpoint: &IMMDevice) -> Option<String> {
    // SAFETY: the connector's allocated ID is copied before freeing it.
    unsafe {
        let topology = endpoint.Activate::<IDeviceTopology>(CLSCTX_ALL, None).ok()?;
        let id = topology.GetConnector(0).ok()?.GetDeviceIdConnectedTo().ok()?;
        if id.is_null() { return None; }
        let filter = id.to_string().ok();
        CoTaskMemFree(Some(id.0.cast()));
        filter.filter(|s| !s.is_empty())
    }
}

/// Only an unplugged Audio Sink with an identifiable KS filter is actionable.
/// Active unified render endpoints take precedence over old unplugged entries.
#[derive(Default)]
struct StereoProbe {
    active: bool,
    uncertain: bool,
    unplugged: Option<String>,
}

impl StereoProbe {
    fn observe(&mut self, state: DEVICE_STATE, filter: Option<String>) {
        let Some(filter) = filter else { self.uncertain = true; return };
        let lower = filter.to_ascii_lowercase();
        if lower.contains(r"\\?\bthhfenum") {
            // A call may own this endpoint. Never reconnect over it.
            if state == DEVICE_STATE_ACTIVE { self.uncertain = true; }
        } else if state == DEVICE_STATE_ACTIVE {
            self.active = true;
        } else if state == DEVICE_STATE_UNPLUGGED && lower.contains(r"\\?\bthenum#{0000110b-0000-1000-8000-00805f9b34fb}") {
            if self.unplugged.as_ref().is_some_and(|f| !f.eq_ignore_ascii_case(&filter)) {
                self.uncertain = true;
            }
            self.unplugged = Some(filter);
        } else if state != DEVICE_STATE_UNPLUGGED {
            self.uncertain = true;
        }
    }

    fn status(&self) -> Option<bool> {
        if self.active { Some(true) }
        else if !self.uncertain && self.unplugged.is_some() { Some(false) }
        else { None }
    }
}

fn stereo_probe(devices: &IMMDeviceEnumerator, address: u64) -> windows::core::Result<StereoProbe> {
    let mut probe = StereoProbe::default();
    let Some(target) = bluetooth::container_guid(address).filter(|id| *id != GUID::zeroed()) else { return Ok(probe) };
    // SAFETY: the collection and all queried endpoints stay alive for the duration of the calls.
    unsafe {
        let endpoints = devices.EnumAudioEndpoints(eRender, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0))?;
        for i in 0..endpoints.GetCount()? {
            let endpoint = endpoints.Item(i)?;
            let Some(id) = container_of(&endpoint) else {
                if endpoint.GetState()? == DEVICE_STATE_ACTIVE { probe.uncertain = true; }
                continue;
            };
            if id != target { continue; }
            probe.observe(endpoint.GetState()?, filter_of(&endpoint));
            if probe.active { break; }
        }
    }
    Ok(probe)
}

/// None means no reliable conclusion. Only Some(false) offers an A2DP reconnect.
pub fn stereo_endpoint_active(address: u64) -> io::Result<Option<bool>> {
    let devices = enumerator().map_err(other)?;
    Ok(stereo_probe(&devices, address).map_err(other)?.status())
}

/// Recheck immediately before issuing the request. Do not touch an active
/// endpoint, a capture filter, Hands-Free, volume or the default device.
pub fn reconnect_stereo(address: u64) -> io::Result<()> {
    let devices = enumerator().map_err(other)?;
    let probe = stereo_probe(&devices, address).map_err(other)?;
    match (probe.status(), probe.unplugged) {
        (Some(true), _) => Ok(()),
        (Some(false), Some(filter)) => send_one_shot(&devices, &filter, KSPROPERTY_ONESHOT_RECONNECT).map_err(other),
        _ => Err(io::Error::new(io::ErrorKind::NotFound, "no unambiguous unplugged A2DP endpoint for this pair")),
    }
}

/// The KS filters (BTHENUM = A2DP, BTHHFENUM = Hands-Free) wired to the pair's audio endpoints;
/// only the Hands-Free ones when `hands_free_only`.
fn filters(devices: &IMMDeviceEnumerator, address: u64, hands_free_only: bool) -> windows::core::Result<Vec<String>> {
    let Some(container) = bluetooth::container_id(address) else { return Ok(Vec::new()) };
    let mut filters = Vec::new();
    // SAFETY: COM calls on live objects; the connected-to ID is freed after copying it.
    unsafe {
        let endpoints = devices.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0))?;
        for i in 0..endpoints.GetCount()? {
            let Ok(endpoint) = endpoints.Item(i) else { continue };
            if !container_of(&endpoint).is_some_and(|c| same(&c, &container)) {
                continue;
            }
            let Some(filter) = filter_of(&endpoint) else { continue };
            let lower = filter.to_ascii_lowercase();
            let hands_free = lower.contains(r"\\?\bthhfenum");
            if (hands_free || (!hands_free_only && lower.contains(r"\\?\bthenum"))) && !filters.contains(&filter) {
                filters.push(filter);
            }
        }
    }
    Ok(filters)
}

/// What the check of a pair's speaker endpoint found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderFormat {
    /// No active speaker endpoint of the pair.
    NoEndpoint,
    /// Windows can open the endpoint in its format.
    Ok { rate: u32 },
    /// Issue #29: the endpoint's stored format does not match the link, so nothing plays.
    /// `link_rates` are the rates the endpoint takes in exclusive mode instead.
    Mismatch { rate: u32, link_rates: Vec<u32> },
}

/// Opens the pair's active speaker endpoint in shared mode, as any player would, without
/// playing. When that fails with AUDCLNT_E_UNSUPPORTED_FORMAT the endpoint's stored format
/// (Sound settings > device > format) differs from the A2DP link's: the rates the endpoint takes
/// are probed, to log what would repair it.
pub fn check_render_format(address: u64) -> io::Result<RenderFormat> {
    let Some(container) = bluetooth::container_id(address) else { return Ok(RenderFormat::NoEndpoint) };
    let devices = enumerator().map_err(other)?;
    // SAFETY: COM calls on live objects; the mix format is freed after use.
    unsafe {
        let endpoints = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(other)?;
        for i in 0..endpoints.GetCount().map_err(other)? {
            let Ok(endpoint) = endpoints.Item(i) else { continue };
            if !container_of(&endpoint).is_some_and(|c| same(&c, &container)) {
                continue;
            }
            let client = endpoint.Activate::<IAudioClient>(CLSCTX_ALL, None).map_err(other)?;
            let mix = client.GetMixFormat().map_err(other)?;
            let format = *mix;
            // 1 s of buffer; the client is released unstarted.
            let opened = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, mix, None);
            CoTaskMemFree(Some(mix.cast()));
            return Ok(match opened {
                Ok(()) => RenderFormat::Ok { rate: format.nSamplesPerSec },
                Err(e) if e.code() == AUDCLNT_E_UNSUPPORTED_FORMAT => {
                    let link_rates = [44_100u32, 48_000]
                        .into_iter()
                        .filter(|&rate| rate != format.nSamplesPerSec && takes_pcm(&endpoint, rate))
                        .collect();
                    RenderFormat::Mismatch { rate: format.nSamplesPerSec, link_rates }
                }
                Err(e) => return Err(other(e)),
            });
        }
    }
    Ok(RenderFormat::NoEndpoint)
}

/// The endpoint takes 16-bit stereo PCM at `rate` in exclusive mode.
fn takes_pcm(endpoint: &IMMDevice, rate: u32) -> bool {
    let format = WAVEFORMATEX {
        wFormatTag: 1, // WAVE_FORMAT_PCM
        nChannels: 2,
        nSamplesPerSec: rate,
        nAvgBytesPerSec: rate * 4,
        nBlockAlign: 4,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    // SAFETY: a fresh client per probe; the format outlives the call.
    unsafe {
        endpoint
            .Activate::<IAudioClient>(CLSCTX_ALL, None)
            .map(|c| c.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, &format, None) == windows::Win32::Foundation::S_OK)
            .unwrap_or(false)
    }
}

fn send_one_shot(devices: &IMMDeviceEnumerator, filter: &str, property: KSPROPERTY_BTAUDIO) -> windows::core::Result<()> {
    let id = wide(filter);
    let mut request = KSIDENTIFIER::default();
    request.Anonymous.Anonymous = KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: property.0 as u32, Flags: KSPROPERTY_TYPE_GET };
    let mut returned = 0u32;
    // SAFETY: the ID is NUL-terminated; the request is a whole KSPROPERTY with no data.
    unsafe {
        devices.GetDevice(PCWSTR(id.as_ptr())).and_then(|d| d.Activate::<IKsControl>(CLSCTX_ALL, None)).and_then(|c| {
            c.KsProperty(&request, size_of::<KSIDENTIFIER>() as u32, ptr::null_mut(), 0, &mut returned)
        })
    }
}

fn one_shot(address: u64, property: KSPROPERTY_BTAUDIO, hands_free_only: bool) -> io::Result<()> {
    let devices = enumerator().map_err(other)?;
    let filters = filters(&devices, address, hands_free_only).map_err(other)?;
    if filters.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no Bluetooth audio endpoint for the pair"));
    }
    let mut failure = None;
    let mut issued = false;
    for filter in filters {
        let r = send_one_shot(&devices, &filter, property);
        match r {
            Ok(()) => issued = true,
            Err(e) => failure = Some(e),
        }
    }
    match (issued, failure) {
        (true, _) | (false, None) => Ok(()),
        (false, Some(e)) => Err(other(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SINK: &str = r"\\?\BTHENUM#{0000110B-0000-1000-8000-00805F9B34FB}_VID&0001004c#1";
    const HF: &str = r"\\?\BTHHFENUM#BthHFPAudio#1";

    #[test]
    #[ignore = "temporarily switches Windows inputs on an idle PC with WAIR_TEST_INPUT_ADDRESS set"]
    fn live_virtual_mic_input_round_trip() {
        use crate::default_input::DefaultInput;
        use windows::Win32::Media::Audio::{eCommunications, eMultimedia};
        let address = u64::from_str_radix(&std::env::var("WAIR_TEST_INPUT_ADDRESS").unwrap(), 16).unwrap();
        let id = virtual_mic_input(address).unwrap().expect("pair's active Headset");
        assert_eq!(virtual_mic_input(address ^ 1).unwrap(), None);
        let devices = enumerator().unwrap();
        // SAFETY: live COM objects on an initialized thread. Only inspect endpoints and sessions.
        unsafe {
            let endpoints = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).unwrap();
            for i in 0..endpoints.GetCount().unwrap() {
                let endpoint = endpoints.Item(i).unwrap();
                let manager: IAudioSessionManager2 = endpoint.Activate(CLSCTX_ALL, None).unwrap();
                let sessions = manager.GetSessionEnumerator().unwrap();
                for j in 0..sessions.GetCount().unwrap() {
                    assert_ne!(sessions.GetSession(j).unwrap().GetState().unwrap(), AudioSessionStateActive, "recording in progress");
                }
            }
        }
        let read = || [eConsole, eMultimedia, eCommunications].map(|role| default_input(role).unwrap().expect("current input"));
        let before = read();
        assert!(before.iter().all(|old| *old != id && input_active(old).unwrap()), "select a different input first");
        let mut input = DefaultInput::capture();
        input.follow(address ^ 1);
        assert_eq!(read(), before, "wait for the matching Headset");
        input.follow(address);
        let connected = read();
        drop(input);
        assert_eq!(read(), before, "restore the exact previous endpoint for each role");
        assert!(connected.iter().all(|selected| *selected == id), "all roles should use the pair's Headset");
    }

    #[test]
    fn only_a_known_unplugged_audio_sink_can_request_reconnect() {
        let mut probe = StereoProbe::default();
        assert_eq!(probe.status(), None);
        for filter in [HF, r"\\?\BTHENUM#{0000110a-0000-1000-8000-00805f9b34fb}", r"\\?\USB#1"] {
            probe.observe(DEVICE_STATE_UNPLUGGED, Some(filter.into()));
            assert_eq!(probe.status(), None);
        }
        probe.observe(DEVICE_STATE_UNPLUGGED, Some(SINK.into()));
        probe.observe(DEVICE_STATE_UNPLUGGED, Some(SINK.to_ascii_lowercase()));
        assert_eq!(probe.status(), Some(false));
        probe.observe(DEVICE_STATE_UNPLUGGED, Some(format!("{SINK}2")));
        assert_eq!(probe.status(), None);
    }

    #[test]
    fn an_active_render_endpoint_wins_even_with_a_unified_filter() {
        for filter in [SINK, r"\\?\SWD#MMDEVAPI#Unified"] {
            let mut probe = StereoProbe::default();
            probe.observe(DEVICE_STATE_UNPLUGGED, Some(SINK.into()));
            probe.observe(DEVICE_STATE_ACTIVE, Some(filter.into()));
            assert_eq!(probe.status(), Some(true));
        }
    }

    #[test]
    fn hands_free_or_unreadable_active_endpoint_blocks_a_reconnect() {
        for filter in [Some(HF.into()), None] {
            let mut probe = StereoProbe::default();
            probe.observe(DEVICE_STATE_ACTIVE, filter);
            probe.observe(DEVICE_STATE_UNPLUGGED, Some(SINK.into()));
            assert_eq!(probe.status(), None);
        }
    }

    /// Reads only: the default output and the pair's audio filters.
    /// `WAIR_AAP_ADDRESS=AABBCCDDEEFF cargo test -p wair-win live_audio -- --ignored --nocapture`
    #[test]
    #[ignore = "needs a paired pair"]
    fn live_audio_reads_the_pairs_endpoints() {
        let address = u64::from_str_radix(&std::env::var("WAIR_AAP_ADDRESS").expect("WAIR_AAP_ADDRESS"), 16).unwrap();
        println!("container: {:?}", bluetooth::container_id(address).map(|g| g.data1));
        println!("default output: {:?}", is_default_output(address));
        println!("filters: {:?}", filters(&enumerator().unwrap(), address, false));
        println!("render format: {:?}", check_render_format(address));
        println!("hands-free mic in use: {:?}", hands_free_mic_in_use(address));
    }
}
