//! Read-only diagnostics for Windows' audio stack and built-in spatial sound settings
//! (Windows Sonic, Dolby Atmos, DTS Headphone:X, etc.) to catch double-spatialization conflicts.

use std::io;

use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::core::{PCWSTR, PWSTR};

use crate::audio::{self, RenderFormat};
use crate::{com, wide};

const ZERO_GUID: &str = "{00000000-0000-0000-0000-000000000000}";
const WINDOWS_SONIC_GUID: &str = "b53d940c-b846-4831-9f76-d102b9b725a0";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SpatialConflict {
    #[default]
    Unknown,
    None,
    WindowsSonic,
    ThirdParty(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenderFormatStatus {
    #[default]
    NotChecked,
    Failed,
    Supported,
    Mismatch { suggested_rate: Option<u32> },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpatialDiagnostics {
    pub default_endpoint_id: Option<String>,
    pub default_is_airpods: Option<bool>,
    pub stereo_active: Option<bool>,
    pub render_format: RenderFormatStatus,
    pub virtual_cable_present: bool,
    pub conflict: SpatialConflict,
}

/// Inspects the current default render endpoint, AirPods stereo status, format agreement,
/// installed virtual cable devices, and Windows spatial sound registry flags.
pub fn inspect(address: Option<u64>) -> SpatialDiagnostics {
    let mut diag = SpatialDiagnostics::default();
    if com::ensure_mta().is_err() {
        return diag;
    }

    if let Some(addr) = address {
        diag.stereo_active = audio::stereo_endpoint_active(addr).ok().flatten();
        diag.default_is_airpods = audio::is_default_output(addr).ok();
    }
    diag.render_format = render_format_status(address, audio::check_render_format);

    unsafe {
        let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return diag;
        };

        if let Ok(default_dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)
            && let Ok(id) = default_dev.GetId()
        {
            let id_str = pwstr_to_string(id);
            diag.conflict = read_spatial_sound_state(&id_str);
            diag.default_endpoint_id = Some(id_str);
        }

        if let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            && let Ok(count) = collection.GetCount()
        {
            for i in 0..count {
                if let Ok(dev) = collection.Item(i) {
                    let id_str = dev.GetId().ok().map(|id| pwstr_to_string(id)).unwrap_or_default();
                    let friendly = endpoint_friendly_name(&dev);
                    if endpoint_is_virtual_cable(&id_str, friendly.as_deref()) {
                        diag.virtual_cable_present = true;
                        break;
                    }
                }
            }
        }
    }
    diag
}

fn render_format_status(
    address: Option<u64>,
    check: impl FnOnce(u64) -> io::Result<RenderFormat>,
) -> RenderFormatStatus {
    match address.map(check) {
        None | Some(Ok(RenderFormat::NoEndpoint)) => RenderFormatStatus::NotChecked,
        Some(Err(_)) => RenderFormatStatus::Failed,
        Some(Ok(RenderFormat::Ok { .. })) => RenderFormatStatus::Supported,
        Some(Ok(RenderFormat::Mismatch { link_rates, .. })) => {
            RenderFormatStatus::Mismatch { suggested_rate: link_rates.first().copied() }
        }
    }
}

unsafe fn endpoint_friendly_name(endpoint: &IMMDevice) -> Option<String> {
    let store = unsafe { endpoint.OpenPropertyStore(STGM_READ) }.ok()?;
    let mut value = unsafe { store.GetValue(&PKEY_Device_FriendlyName) }.ok()?;
    let name = unsafe {
        let inner = &value.Anonymous.Anonymous;
        if inner.vt == VT_LPWSTR && !inner.Anonymous.pwszVal.is_null() {
            inner.Anonymous.pwszVal.to_string().ok()
        } else {
            None
        }
    };
    unsafe {
        let _ = PropVariantClear(&mut value);
    }
    name
}

/// Checks whether a render endpoint represents a virtual audio cable using its friendly name
/// (since `IMMDevice::GetId()` returns an opaque GUID string).
fn endpoint_is_virtual_cable(_endpoint_id: &str, friendly_name: Option<&str>) -> bool {
    let Some(name) = friendly_name else { return false };
    let low = name.to_ascii_lowercase();
    low.contains("vb-audio") || low.contains("virtual cable") || low.contains("cable input")
}

/// Checks the endpoint's `FxProperties` registry key for enabled Windows spatial sound formats.
fn read_spatial_sound_state(endpoint_id: &str) -> SpatialConflict {
    // Endpoint IDs look like `{0.0.0.00000000}.{guid}` — extract `{guid}`.
    let Some(guid) = endpoint_id.rsplit('.').next().filter(|g| g.starts_with('{') && g.ends_with('}')) else {
        return SpatialConflict::Unknown;
    };
    let subkey = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\{guid}\FxProperties"
    );
    let subkey_w = wide(&subkey);
    let mut hkey = Default::default();
    let open = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(subkey_w.as_ptr()), Some(0), KEY_READ, &mut hkey) };
    if open.is_err() {
        return SpatialConflict::Unknown;
    }

    // Known Windows Spatial Audio FX format GUID property key (PKEY_AudioEndpoint_SpatialAudio_Format).
    let spatial_value_name = wide("{994649c0-9262-4e43-8a6b-26c6244f6609},0");
    let mut buf = [0u8; 512];
    let mut size = buf.len() as u32;
    let mut reg_type = REG_VALUE_TYPE::default();
    let query = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(spatial_value_name.as_ptr()),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    let query_result = if query.is_ok() { Ok(()) } else { Err(query.0) };
    decode_spatial_reg_value(query_result, reg_type.0, &buf[..(size as usize).min(buf.len())])
}

/// Decodes a `RegQueryValueExW` result for the endpoint spatial-audio property without conflating
/// read failures or unrecognized formats with "confirmed off".
fn decode_spatial_reg_value(query: Result<(), u32>, reg_type: u32, raw: &[u8]) -> SpatialConflict {
    if query.is_err() {
        return SpatialConflict::Unknown;
    }
    if reg_type != REG_SZ.0 && reg_type != REG_EXPAND_SZ.0 {
        return SpatialConflict::Unknown;
    }
    if raw.len() % 2 != 0 {
        return SpatialConflict::Unknown;
    }
    let units: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    let Ok(decoded) = String::from_utf16(&units[..end]) else {
        return SpatialConflict::Unknown;
    };
    let trimmed = decoded.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == ZERO_GUID {
        SpatialConflict::None
    } else if trimmed.contains(WINDOWS_SONIC_GUID) || trimmed.contains("sonic") {
        SpatialConflict::WindowsSonic
    } else if trimmed.contains("dolby") || trimmed.contains("atmos") {
        SpatialConflict::ThirdParty("Dolby Atmos".into())
    } else if trimmed.contains("dts") {
        SpatialConflict::ThirdParty("DTS Headphone:X".into())
    } else {
        SpatialConflict::Unknown
    }
}

unsafe fn pwstr_to_string(p: PWSTR) -> String {
    let s = unsafe { p.to_string().unwrap_or_default() };
    unsafe { CoTaskMemFree(Some(p.as_ptr().cast())) };
    s
}

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;

    use super::*;

    fn utf16le_bytes(s: &str) -> Vec<u8> {
        s.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect()
    }

    #[test]
    fn render_format_is_not_checked_without_connection() {
        assert_eq!(SpatialDiagnostics::default().render_format, RenderFormatStatus::NotChecked);
        assert_eq!(
            render_format_status(None, |_| panic!("format check needs a connected pair")),
            RenderFormatStatus::NotChecked,
        );
    }

    #[test]
    fn render_format_is_not_checked_without_active_endpoint() {
        assert_eq!(
            render_format_status(Some(1), |_| Ok(RenderFormat::NoEndpoint)),
            RenderFormatStatus::NotChecked,
        );
    }

    #[test]
    fn render_format_reports_query_failure() {
        assert_eq!(
            render_format_status(Some(1), |_| Err(io::ErrorKind::PermissionDenied.into())),
            RenderFormatStatus::Failed,
        );
    }

    #[test]
    fn render_format_reports_explicit_support() {
        assert_eq!(
            render_format_status(Some(1), |_| Ok(RenderFormat::Ok { rate: 48_000 })),
            RenderFormatStatus::Supported,
        );
    }

    #[test]
    fn render_format_reports_mismatch_with_or_without_suggested_rate() {
        assert_eq!(
            render_format_status(Some(1), |_| Ok(RenderFormat::Mismatch {
                rate: 48_000,
                link_rates: vec![44_100, 32_000],
            })),
            RenderFormatStatus::Mismatch { suggested_rate: Some(44_100) },
        );
        assert_eq!(
            render_format_status(Some(1), |_| Ok(RenderFormat::Mismatch { rate: 48_000, link_rates: vec![] })),
            RenderFormatStatus::Mismatch { suggested_rate: None },
        );
    }

    #[test]
    fn recognizes_virtual_cable_by_friendly_name_with_guid_endpoint_id() {
        let guid_id = "{0.0.0.00000000}.{3b1a6762-696a-442e-852a-39fa9109bd45}";
        assert!(endpoint_is_virtual_cable(guid_id, Some("VB-Audio Virtual Cable")));
        assert!(endpoint_is_virtual_cable(guid_id, Some("CABLE Input (VB-Audio Virtual Cable)")));
        assert!(!endpoint_is_virtual_cable(guid_id, Some("AirPods Pro 3")));
        assert!(!endpoint_is_virtual_cable(guid_id, None));
    }

    #[test]
    fn decodes_spatial_registry_values_distinguishing_errors_unknown_off_and_enabled() {
        // Read failure (e.g. ERROR_ACCESS_DENIED = 5) -> Unknown, never None.
        assert_eq!(decode_spatial_reg_value(Err(5), REG_SZ.0, &[]), SpatialConflict::Unknown);
        assert_eq!(decode_spatial_reg_value(Err(ERROR_FILE_NOT_FOUND.0), 0, &[]), SpatialConflict::Unknown);

        // Explicit off via empty string or zero GUID -> None.
        assert_eq!(decode_spatial_reg_value(Ok(()), REG_SZ.0, &utf16le_bytes("")), SpatialConflict::None);
        assert_eq!(decode_spatial_reg_value(Ok(()), REG_SZ.0, &utf16le_bytes(ZERO_GUID)), SpatialConflict::None);

        // Unrecognized registry type or unknown GUID string -> Unknown.
        assert_eq!(decode_spatial_reg_value(Ok(()), 3 /* REG_BINARY */, &[1, 2, 3, 4]), SpatialConflict::Unknown);
        assert_eq!(
            decode_spatial_reg_value(Ok(()), REG_SZ.0, &utf16le_bytes("{11111111-2222-3333-4444-555555555555}")),
            SpatialConflict::Unknown
        );

        // Enabled Windows Sonic / Dolby Atmos / DTS.
        assert_eq!(
            decode_spatial_reg_value(Ok(()), REG_SZ.0, &utf16le_bytes("{b53d940c-b846-4831-9f76-d102b9b725a0}")),
            SpatialConflict::WindowsSonic
        );
        assert_eq!(
            decode_spatial_reg_value(Ok(()), REG_EXPAND_SZ.0, &utf16le_bytes("Dolby Atmos for Headphones")),
            SpatialConflict::ThirdParty("Dolby Atmos".into())
        );
        assert_eq!(
            decode_spatial_reg_value(Ok(()), REG_SZ.0, &utf16le_bytes("DTS Headphone:X")),
            SpatialConflict::ThirdParty("DTS Headphone:X".into())
        );
    }
}
