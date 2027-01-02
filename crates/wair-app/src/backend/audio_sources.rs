//! Multi-device Bluetooth audio input (A2DP Sink) via Windows' `AudioPlaybackConnection`.
//! Paired phones and tablets (iPhone, Android, iPad, etc.) stream into Windows' audio mixer and
//! play out through the current default output (AirPods) together with PC audio.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use wair_win::audio_sink::{self, SinkStatus};

use super::{Core, get, lock};

pub use wair_win::audio_sink::SinkStatus as AudioSourceStatus;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const UXPLAY_URL: &str =
    "https://github.com/leapbtw/uxplay-windows/releases/download/2.0.0.1736/uxplay-windows.zip";
const UXPLAY_SHA256: &str =
    "9d3a51c15fc9db857351195e7eb7bbb21700d9ae25d936a54bcf8536b62cca18";
const OLD_ARGS: &str = "-n super-airpods -nh -vs 0";
// Reduce attenuation at intermediate sender volumes, retaining the 0 dB ceiling.
const UXPLAY_ARGS: &str = "-n super-airpods -nh -vs 0 -db -18:0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AirPlayState {
    #[default]
    Missing,
    Downloading(u8),
    Cancelling,
    Preparing,
    DownloadFailed,
    Stopped,
    Running,
}

static AIRPLAY_CHILD: OnceLock<Mutex<Option<Child>>> = OnceLock::new();
static WORKER: Mutex<Option<thread::JoinHandle<()>>> = Mutex::new(None);
static AIRPLAY_DL: OnceLock<Mutex<Option<AirPlayState>>> = OnceLock::new();

fn airplay_slot() -> &'static Mutex<Option<Child>> { AIRPLAY_CHILD.get_or_init(|| Mutex::new(None)) }
fn dl_slot() -> &'static Mutex<Option<AirPlayState>> { AIRPLAY_DL.get_or_init(|| Mutex::new(None)) }

fn managed_uxplay_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("WPods").join("uxplay"))
}

fn find_uxplay() -> Option<PathBuf> {
    wair_win::audio::receiver_paths().into_iter().find(|path| path.is_file())
}

pub fn airplay_state() -> AirPlayState {
    let mut slot = lock(airplay_slot());
    if let Some(child) = slot.as_mut() {
        match child.try_wait() {
            Ok(None) => return AirPlayState::Running,
            _ => *slot = None,
        }
    }
    drop(slot);
    let state = *lock(dl_slot());
    if let Some(active @ (AirPlayState::Downloading(_) | AirPlayState::Preparing | AirPlayState::Cancelling)) = state {
        return active;
    }
    if find_uxplay().is_some() {
        return AirPlayState::Stopped;
    }
    state.unwrap_or(AirPlayState::Missing)
}

fn verify_sha256(file: &Path, expected: &str) -> bool {
    let Ok(out) = system_tool("certutil.exe")
        .args(["-hashfile"])
        .arg(file)
        .arg("SHA256")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let expected = expected.trim().to_ascii_lowercase();
    text.lines().any(|line| {
        let clean: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        clean.eq_ignore_ascii_case(&expected)
    })
}

// The size and hash belong to the same pinned archive. Only a verified archive is extracted.
const ZIP_BYTES: u64 = 113_529_789;

fn system_tool(name: &str) -> Command {
    let dir = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let mut cmd = Command::new(PathBuf::from(dir).join("System32").join(name));
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn proxy_for_curl() -> Option<String> {
    if ["HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"].iter().any(|k| std::env::var_os(k).is_some()) { return None; }
    // curl doesn't read Windows' manual proxy. Respect an enabled local proxy, without
    // passing proxy credentials on the command line or overriding explicit curl settings.
    let query = |name: &str| -> Option<String> {
        let out = system_tool("reg.exe").args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", name]).output().ok()?;
        if !out.status.success() { return None; }
        String::from_utf8_lossy(&out.stdout).split_whitespace().last().map(str::to_owned)
    };
    if query("ProxyEnable")? != "0x1" { return None; }
    let proxy = query("ProxyServer")?;
    let (host, port) = proxy.split_once(':')?;
    if !matches!(host, "127.0.0.1" | "localhost") || port.parse::<u16>().ok()? == 0 { return None; }
    Some(format!("http://{proxy}"))
}

fn progress(bytes: u64) -> u8 { (bytes.saturating_mul(100) / ZIP_BYTES).min(99) as u8 }

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

// Polling keeps cancellation responsive even while DNS or the server is stalled.
fn run_child(cmd: &mut Command, mut tick: impl FnMut() -> bool) -> Result<(), String> {
    if !tick() { return Err("cancelled".into()); }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return if status.success() { Ok(()) } else { Err(format!("exit {status}")) },
            Ok(None) if tick() => thread::sleep(Duration::from_millis(120)),
            result => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(result.err().map_or_else(|| "cancelled".into(), |e| e.to_string()));
            }
        }
    }
}

fn install_uxplay(dir: &Path, slot: &Mutex<Option<AirPlayState>>, notify: impl Fn(), url: &str) -> Result<(), String> {
    use std::fs;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let temp = dir.join(format!(".staging-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    fs::create_dir(&temp).map_err(|e| e.to_string())?;
    let temp = Scratch(temp);
    let zip = temp.0.join("audio.zip.part");
    let extracted = temp.0.join("extracted");
    let active = || matches!(*lock(slot), Some(AirPlayState::Downloading(_)));
    let mut cmd = system_tool("curl.exe");
    if let Some(proxy) = proxy_for_curl() { cmd.env("HTTPS_PROXY", proxy); }
    cmd.args(["-q", "-fsSL", "--proto", "=https", "--connect-timeout", "15", "--max-time", "900",
        "--speed-limit", "1024", "--speed-time", "30", "--retry", "2", "--retry-all-errors", "--retry-max-time", "120", "-o"])
        .arg(&zip).arg(url);
    run_child(&mut cmd, || {
        let bytes = fs::File::open(&zip).and_then(|f| f.metadata()).map_or(0, |m| m.len());
        let mut state = lock(slot);
        let Some(AirPlayState::Downloading(old)) = state.as_mut() else { return false };
        let pct = progress(bytes);
        if *old != pct { *old = pct; drop(state); notify(); }
        true
    })?;
    if !active() { return Err("cancelled".into()); }
    if fs::metadata(&zip).map_err(|e| e.to_string())?.len() != ZIP_BYTES || !verify_sha256(&zip, UXPLAY_SHA256) {
        return Err("archive size or SHA-256 mismatch".into());
    }
    {
        let mut state = lock(slot);
        if !matches!(*state, Some(AirPlayState::Downloading(_))) { return Err("cancelled".into()); }
        *state = Some(AirPlayState::Preparing);
    }
    notify();
    fs::create_dir(&extracted).map_err(|e| e.to_string())?;
    run_child(system_tool("tar.exe").arg("-xf").arg(&zip).arg("-C").arg(&extracted),
        || *lock(slot) == Some(AirPlayState::Preparing))?;
    if !extracted.join("uxplay-windows.exe").is_file() { return Err("missing receiver".into()); }
    let mut state = lock(slot);
    if *state != Some(AirPlayState::Preparing) { return Err("cancelled".into()); }
    fs::rename(&extracted, dir.join("2.0.0.1736")).map_err(|e| e.to_string())?;
    *state = None;
    Ok(())
}

fn cancel(slot: &Mutex<Option<AirPlayState>>) {
    let mut state = lock(slot);
    if matches!(*state, Some(AirPlayState::Downloading(_) | AirPlayState::Preparing)) {
        *state = Some(AirPlayState::Cancelling);
    }
}

fn write_audio_only_args() {
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let cfg_dir = appdata.join("leapbtw").join("uxplay-windows");
        if std::fs::create_dir_all(&cfg_dir).is_ok() {
            let file = cfg_dir.join("arguments.txt");
            if !file.exists() || std::fs::read_to_string(&file).is_ok_and(|s| s.trim() == OLD_ARGS) {
                let _ = std::fs::write(file, UXPLAY_ARGS);
            }
        }
    }
}

/// Estimated Bluetooth radio airtime weights (100 = comfortable single-adapter ceiling).
/// Calibrated so one A2DP Sink source plus AirPods output already exceeds 100% on a single PC adapter.
pub const LOAD_CAPACITY: u32 = 100;
pub const LOAD_PERIPHERALS: u32 = 10;
pub const LOAD_AIRPODS_OUT: u32 = 40;
pub const LOAD_MIC_UP: u32 = 25;
pub const LOAD_A2DP_SOURCE: u32 = 55;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadBand {
    Ok,
    High,
    Overloaded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadKind {
    Output,
    Mic,
    Source,
    Peripherals,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadSegment {
    pub kind: LoadKind,
    pub label: String,
    pub units: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BluetoothLoad {
    pub total: u32,
    pub band: LoadBand,
    pub segments: Vec<LoadSegment>,
}

impl BluetoothLoad {
    /// Estimates concurrent 2.4 GHz Bluetooth load across AirPods output, optional mic uplink,
    /// active/connecting A2DP Sink sources, and a small baseline for BLE peripherals.
    pub fn estimate(
        airpods_connected: bool,
        mic_active: bool,
        sources: &[AudioSourceItem],
    ) -> Self {
        let mut segments = Vec::new();
        if airpods_connected {
            segments.push(LoadSegment { kind: LoadKind::Output, label: String::new(), units: LOAD_AIRPODS_OUT });
        }
        if mic_active {
            segments.push(LoadSegment { kind: LoadKind::Mic, label: String::new(), units: LOAD_MIC_UP });
        }
        for s in sources {
            if matches!(s.status, SinkStatus::Connected | SinkStatus::Connecting) {
                segments.push(LoadSegment { kind: LoadKind::Source, label: s.name.clone(), units: LOAD_A2DP_SOURCE });
            }
        }
        segments.push(LoadSegment { kind: LoadKind::Peripherals, label: String::new(), units: LOAD_PERIPHERALS });
        let total: u32 = segments.iter().map(|s| s.units).sum();
        let band = if total > LOAD_CAPACITY {
            LoadBand::Overloaded
        } else if total >= 80 {
            LoadBand::High
        } else {
            LoadBand::Ok
        };
        Self { total, band, segments }
    }

    /// Projected load if one more A2DP Sink source connects.
    pub fn after_adding_source(&self) -> u32 { self.total + LOAD_A2DP_SOURCE }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSourceItem {
    pub id: String,
    pub name: String,
    pub status: SinkStatus,
}

#[derive(Clone, Debug, Default)]
pub struct AudioSourcesView {
    pub route: wair_win::audio::Transfer,
    pub gain_failed: bool,
    pub stopping: bool,
    pub receiver_failed: bool,
    pub loading: bool,
    pub error: bool,
    pub airplay: AirPlayState,
    pub devices: Vec<AudioSourceItem>,
}

impl Core {
    pub(super) fn init_audio_sources(self: &Arc<Self>) {
        audio_sink::set_on_change(|| {
            if let Some(core) = get() {
                core.refresh_audio_sources();
            }
        });
    }

    pub fn cancel_airplay_download(&self) {
        cancel(dl_slot());
        self.mark();
    }

    pub(super) fn shutdown_download(&self) {
        let worker = lock(&WORKER).take();
        cancel(dl_slot());
        if let Some(worker) = worker { let _ = worker.join(); }
    }

    pub fn download_airplay(self: &Arc<Self>) {
        let mut worker = lock(&WORKER);
        if lock(&self.dirty).stopped || worker.as_ref().is_some_and(|w| !w.is_finished()) || find_uxplay().is_some() { return; }
        *lock(dl_slot()) = Some(AirPlayState::Downloading(0));
        self.mark();
        let core = self.clone();
        match thread::Builder::new().name("airplay-download".into()).spawn(move || {
            let result = managed_uxplay_dir().ok_or_else(|| "LOCALAPPDATA unavailable".to_string())
                .and_then(|dir| install_uxplay(&dir, dl_slot(), || core.mark(), UXPLAY_URL));
            let mut state = lock(dl_slot());
            *state = match result {
                Err(e) if *state != Some(AirPlayState::Cancelling) => {
                    log::warn!("airplay download failed: {e}");
                    Some(AirPlayState::DownloadFailed)
                }
                _ => None,
            };
            drop(state);
            core.mark();
        }) {
            Ok(handle) => *worker = Some(handle),
            Err(e) => {
                log::warn!("airplay worker failed: {e}");
                *lock(dl_slot()) = Some(AirPlayState::DownloadFailed);
                self.mark();
            }
        }
    }

    pub fn probe_transfer(self: &Arc<Self>, gain: Option<(String, i32)>) {
        static SERIAL: Mutex<()> = Mutex::new(());
        let core = self.clone();
        let _ = thread::Builder::new().name("transfer-levels".into()).spawn(move || {
            let _guard = if gain.is_some() { lock(&SERIAL) }
                else if let Ok(guard) = SERIAL.try_lock() { guard } else { return };
            let names: Vec<_> = lock(&core.audio_sources).devices.iter().map(|d| d.name.clone()).collect();
            let failed = gain.map(|(name, db)| !wair_win::audio::set_phone_gain(&names, &name, db));
            let route = wair_win::audio::transfer(&names);
            let mut state = lock(&core.audio_sources);
            if let Some(value) = failed { state.gain_failed = value; }
            state.route = route;
            drop(state);
            core.mark();
        });
    }

    pub fn refresh_audio_sources(self: &Arc<Self>) {
        {
            let mut state = lock(&self.audio_sources);
            if state.loading {
                return;
            }
            state.loading = true;
            state.error = false;
        }
        self.mark();
        let core = self.clone();
        let _ = thread::Builder::new().name("audio-sources".into()).spawn(move || {
            match audio_sink::list_sources() {
                Ok(list) => {
                    let mut state = lock(&core.audio_sources);
                    state.loading = false;
                    state.error = false;
                    state.devices = list
                        .into_iter()
                        .map(|d| AudioSourceItem { id: d.id, name: d.name, status: d.status })
                        .collect();
                }
                Err(e) => {
                    log::warn!("audio sources: list failed: {e}");
                    let mut state = lock(&core.audio_sources);
                    state.loading = false;
                    state.error = true;
                }
            }
            core.mark();
        });
    }

    pub fn connect_audio_source(self: &Arc<Self>, id: String) {
        {
            let mut state = lock(&self.audio_sources);
            if let Some(item) = state.devices.iter_mut().find(|d| d.id == id) {
                if item.status == SinkStatus::Connecting {
                    return;
                }
                item.status = SinkStatus::Connecting;
            }
        }
        self.mark();
        let core = self.clone();
        let _ = thread::Builder::new().name("audio-source-open".into()).spawn(move || {
            let status = match audio_sink::connect(&id) {
                Ok(s) => s,
                Err(e) => {
                    log::warn!("audio sources: connect failed for {id}: {e}");
                    SinkStatus::Failed
                }
            };
            {
                let mut state = lock(&core.audio_sources);
                if let Some(item) = state.devices.iter_mut().find(|d| d.id == id) {
                    item.status = status;
                }
            }
            core.mark();
        });
    }

    pub fn disconnect_audio_source(self: &Arc<Self>, id: String) {
        {
            let mut state = lock(&self.audio_sources);
            if let Some(item) = state.devices.iter_mut().find(|d| d.id == id) {
                item.status = SinkStatus::Disconnected;
            }
        }
        self.mark();
        let core = self.clone();
        let _ = thread::Builder::new().name("audio-source-close".into()).spawn(move || {
            audio_sink::disconnect(&id);
            core.mark();
        });
    }

    pub fn connect_all_audio_sources(self: &Arc<Self>) {
        let ids: Vec<String> = lock(&self.audio_sources)
            .devices
            .iter()
            .filter(|d| !matches!(d.status, SinkStatus::Connected | SinkStatus::Connecting))
            .map(|d| d.id.clone())
            .collect();
        for id in ids {
            self.connect_audio_source(id);
        }
    }

    pub fn disconnect_all_audio_sources(self: &Arc<Self>) {
        {
            let mut state = lock(&self.audio_sources);
            for d in &mut state.devices {
                d.status = SinkStatus::Disconnected;
            }
        }
        self.mark();
        let core = self.clone();
        let _ = thread::Builder::new().name("audio-source-close-all".into()).spawn(move || {
            audio_sink::disconnect_all();
            core.mark();
        });
    }

    pub fn start_airplay(&self) {
        {
            let mut view = lock(&self.audio_sources);
            if view.stopping { return; }
            view.receiver_failed = false;
        }
        let Some(path) = find_uxplay() else {
            lock(&self.audio_sources).airplay = AirPlayState::Missing;
            self.mark();
            return;
        };
        let mut slot = lock(airplay_slot());
        if let Some(child) = slot.as_mut()
            && matches!(child.try_wait(), Ok(None))
        {
            return;
        }
        // A tray instance can survive a frontend restart. Leave its lifecycle alone.
        if !wair_win::audio::receivers().is_empty() { return; }
        let mut cmd = Command::new(&path);
        if let Some(dir) = path.parent() {
            cmd.current_dir(dir);
        }
        // Configure uxplay-windows for audio-only (no video mirroring, saves Wi-Fi bandwidth).
        write_audio_only_args();
        match cmd.spawn() {
            Ok(child) => {
                *slot = Some(child);
                lock(&self.audio_sources).airplay = AirPlayState::Running;
            }
            Err(e) => {
                log::warn!("airplay: failed to start {}: {e}", path.display());
                lock(&self.audio_sources).receiver_failed = true;
                *slot = None;
                lock(&self.audio_sources).airplay = AirPlayState::Stopped;
            }
        }
        drop(slot);
        self.mark();
    }

    /// Shutdown only closes the child we launched. An explicit Stop also closes
    /// a previous instance still running from one of our own install paths.
    pub(super) fn stop_airplay(&self) {
        let mut slot = lock(airplay_slot());
        if let Some(child) = slot.as_mut() {
            if matches!(child.try_wait(), Ok(None)) && !wair_win::audio::stop_receiver(child.id()) {
                let _ = child.kill();
            }
            let _ = child.try_wait();
        }
        *slot = None;
    }

    pub fn stop_airplay_manually(self: &Arc<Self>) {
        {
            let mut view = lock(&self.audio_sources);
            if view.stopping { return; }
            view.stopping = true;
            view.receiver_failed = false;
        }
        self.mark();
        let core = self.clone();
        if thread::Builder::new().name("airplay-stop".into()).spawn(move || {
            core.stop_airplay();
            for pid in wair_win::audio::receivers() {
                if !wair_win::audio::stop_receiver(pid) {
                    log::warn!("airplay: cannot stop receiver {pid}");
                }
            }
            let remaining = wair_win::audio::receivers();
            let mut view = lock(&core.audio_sources);
            view.stopping = false;
            view.receiver_failed = !remaining.is_empty();
            view.route.receiver_pids = remaining;
            view.route.airplay = false;
            view.route.airplay_muted = false;
            drop(view);
            core.mark();
            core.probe_transfer(None);
        }).is_err() {
            let mut view = lock(&self.audio_sources);
            view.stopping = false;
            view.receiver_failed = true;
            drop(view);
            self.mark();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(name: &str, status: SinkStatus) -> AudioSourceItem {
        AudioSourceItem { id: name.to_string(), name: name.to_string(), status }
    }

    #[test]
    fn airplay_percent_and_cancel_states() {
        assert_eq!(progress(0), 0);
        assert_eq!(progress(ZIP_BYTES / 2 + 1), 50);
        assert_eq!(progress(ZIP_BYTES), 99);
        assert_eq!(progress(u64::MAX), 99);
        let slot = Mutex::new(None);
        cancel(&slot);
        assert_eq!(*lock(&slot), None);
        for phase in [AirPlayState::Downloading(0), AirPlayState::Downloading(61), AirPlayState::Preparing] {
            *lock(&slot) = Some(phase);
            cancel(&slot);
            cancel(&slot);
            assert_eq!(*lock(&slot), Some(AirPlayState::Cancelling));
        }
    }

    #[test]
    fn cancelled_before_transfer_leaves_no_staging_files() {
        let path = std::env::temp_dir().join(format!("airplay-cancel-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        let temp = Scratch(path);
        let slot = Mutex::new(Some(AirPlayState::Cancelling));
        assert_eq!(install_uxplay(&temp.0, &slot, || panic!(), UXPLAY_URL).unwrap_err(), "cancelled");
        assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 0);
    }

    #[test]
    #[ignore = "downloads the pinned 108 MiB receiver into a disposable directory"]
    fn airplay_download_cancel_and_retry() {
        use std::cell::Cell;
        let path = std::env::temp_dir().join(format!("airplay-retry-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        let temp = Scratch(path);
        let slot = Mutex::new(Some(AirPlayState::Downloading(0)));
        let on_progress = || {
            let state = *lock(&slot);
            if matches!(state, Some(AirPlayState::Downloading(1..))) { cancel(&slot); }
        };
        assert_eq!(install_uxplay(&temp.0, &slot, on_progress, UXPLAY_URL).unwrap_err(), "cancelled");
        assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 0);
        *lock(&slot) = Some(AirPlayState::Downloading(0));
        let prepared = Cell::new(false);
        install_uxplay(&temp.0, &slot, || {
            let state = *lock(&slot);
            if state == Some(AirPlayState::Preparing) { prepared.set(true); }
            if let Some(AirPlayState::Downloading(n)) = state && n % 10 == 0 { println!("download {n}%"); }
        }, UXPLAY_URL).unwrap();
        assert!(prepared.get());
        assert_eq!(*lock(&slot), None);
        assert!(temp.0.join("2.0.0.1736/uxplay-windows.exe").is_file());
        assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 1);
    }

    #[test]
    fn bluetooth_load_budget_flags_concurrent_a2dp_overload() {
        let none = BluetoothLoad::estimate(true, false, &[]);
        assert_eq!(none.total, 50);
        assert_eq!(none.band, LoadBand::Ok);

        let with_mic = BluetoothLoad::estimate(true, true, &[]);
        assert_eq!(with_mic.total, 75);
        assert_eq!(with_mic.band, LoadBand::Ok);

        let one = BluetoothLoad::estimate(true, false, &[src("iPhone", SinkStatus::Connected)]);
        assert_eq!(one.total, 105);
        assert_eq!(one.band, LoadBand::Overloaded);

        let two = BluetoothLoad::estimate(
            true,
            false,
            &[src("iPhone", SinkStatus::Connected), src("SU", SinkStatus::Connected)],
        );
        assert_eq!(two.total, 160);
        assert_eq!(two.band, LoadBand::Overloaded);
        assert_eq!(one.after_adding_source(), 160);
    }
}
