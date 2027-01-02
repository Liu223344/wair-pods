//! Read-only Spatial audio diagnostics page: checks Windows spatial sound conflicts
//! (Windows Sonic / Dolby Atmos / DTS), default output routing, AirPods stereo format,
//! virtual audio cable availability, and live head-tracking pose values.

use rune::{El, TextStyle, col, row, text};
use wair_core::device::SpatialMode;
use wair_win::spatial_diag::{RenderFormatStatus, SpatialConflict};

use crate::backend::{Live, Snapshot};
use crate::i18n::{t, tf};
use crate::ui::{self, Pal, blue, label, surface};
use crate::{State, command};

use super::{group, launch};

pub fn spatial_diag(snap: &Snapshot, live: Option<&Live>, p: &Pal) -> Vec<El> {
    let diag = &snap.spatial_diag;
    let mut out = vec![
        text(t("spatial.diag.note"))
            .key("spatial-diag-note")
            .font(TextStyle::new(13.0, 500.0))
            .color(ui::ink().alpha(0.6))
            .wrap()
            .px(6.0),
    ];

    let bar = row()
        .key("spatial-diag-actions")
        .w_full()
        .gap(8.0)
        .px(4.0)
        .child(pill("spatial-diag-refresh", &t("spatial.diag.refresh"), |_: &mut State| {
            command(|c| c.refresh_spatial_diag());
        }))
        .child(pill("spatial-diag-sound", &t("sound.settings"), |_: &mut State| {
            launch("ms-settings:sound");
        }));
    out.push(bar);

    // 1. Windows spatial sound conflict check.
    let (conflict_text, conflict_color) = match &diag.conflict {
        SpatialConflict::None => (t("spatial.diag.conflictNone"), ui::green()),
        SpatialConflict::WindowsSonic => (t("spatial.diag.conflictSonic"), ui::amber()),
        SpatialConflict::ThirdParty(name) => (tf("spatial.diag.conflictThirdParty", &[("name", name)]), ui::amber()),
        SpatialConflict::Unknown => (t("spatial.diag.conflictUnknown"), p.label2),
    };
    let (format_text, format_color) = match diag.render_format {
        RenderFormatStatus::NotChecked => (t("spatial.diag.formatNotChecked"), p.label2),
        RenderFormatStatus::Failed => (t("spatial.diag.formatFailed"), ui::red()),
        RenderFormatStatus::Supported => (t("spatial.diag.formatOk"), ui::green()),
        RenderFormatStatus::Mismatch { suggested_rate: Some(rate) } => {
            (tf("spatial.diag.formatMismatchRate", &[("rate", &rate.to_string())]), ui::amber())
        }
        RenderFormatStatus::Mismatch { suggested_rate: None } => (t("spatial.diag.formatMismatch"), ui::amber()),
    };
    let conflict_rows = vec![
        diag_row("diag-conflict", &t("spatial.diag.windowsSpatial"), &conflict_text, conflict_color, p),
        diag_row(
            "diag-default",
            &t("spatial.diag.defaultOutput"),
            &match diag.default_is_airpods {
                Some(true) => t("spatial.diag.isAirPods"),
                Some(false) => t("spatial.diag.notAirPods"),
                None => t("spatial.diag.unknown"),
            },
            match diag.default_is_airpods {
                Some(true) => ui::green(),
                Some(false) => ui::amber(),
                None => p.label2,
            },
            p,
        ),
        diag_row(
            "diag-stereo",
            &t("spatial.diag.stereoLink"),
            &match diag.stereo_active {
                Some(true) => t("spatial.diag.active"),
                Some(false) => t("spatial.diag.inactive"),
                None => t("spatial.diag.unknown"),
            },
            match diag.stereo_active {
                Some(true) => ui::green(),
                Some(false) => ui::red(),
                None => p.label2,
            },
            p,
        ),
        diag_row("diag-format", &t("spatial.diag.format"), &format_text, format_color, p),
        diag_row(
            "diag-cable",
            &t("spatial.diag.virtualCable"),
            &t(if diag.virtual_cable_present { "spatial.diag.cableFound" } else { "spatial.diag.cableMissing" }),
            if diag.virtual_cable_present { ui::green() } else { p.label2 },
            p,
        ),
    ];
    out.extend(group("spatial-diag-windows", Some("spatial.diag.sectionWindows"), conflict_rows, p));

    // 2. AirPods head-tracking sensor state.
    let mode_text = match live.map(|l| l.spatial_mode).unwrap_or(SpatialMode::Off) {
        SpatialMode::Off => t("spatial.off"),
        SpatialMode::Fixed => t("spatial.fixed"),
        SpatialMode::HeadTracked => t("spatial.followLaptop"),
    };
    let raw_text = match live.and_then(|l| l.head_pose) {
        Some(pose) => tf("spatial.diag.rawAngles", &[
            ("yaw", &format!("{:+.1}", pose.yaw)),
            ("pitch", &format!("{:+.1}", pose.pitch)),
            ("roll", &format!("{:+.1}", pose.roll)),
        ]),
        None => t("spatial.diag.noPose"),
    };
    let zero_text = match live {
        Some(live) if live.head_calibrated => tf("spatial.diag.zeroAngles", &[
            ("yaw", &format!("{:+.1}", live.head_zero.yaw)),
            ("pitch", &format!("{:+.1}", live.head_zero.pitch)),
        ]),
        _ => t("spatial.diag.notCalibrated"),
    };
    let sensor_rows = vec![
        diag_row("diag-mode", &t("spatial.diag.mode"), &mode_text, ui::ink().alpha(0.86), p),
        diag_row("diag-raw-pose", &t("spatial.diag.rawPose"), &raw_text, ui::ink().alpha(0.86), p),
        diag_row("diag-zero-pose", &t("spatial.diag.zeroPose"), &zero_text, ui::ink().alpha(0.86), p),
    ];
    out.extend(group("spatial-diag-sensor", Some("spatial.diag.sectionSensor"), sensor_rows, p));

    if !matches!(diag.conflict, SpatialConflict::None | SpatialConflict::Unknown) {
        out.push(
            surface(
                col().key("spatial-diag-advice").w_full().padding(14.0).gap(6.0)
                    .child(label(&t("spatial.diag.adviceTitle"), 13.5, 650.0, ui::amber()))
                    .child(text(t("spatial.diag.adviceBody")).font(TextStyle::new(12.5, 500.0)).color(p.label2).wrap()),
                12.0,
                p,
            ),
        );
    }

    out
}

fn diag_row(key: &str, title: &str, value: &str, value_color: rune::Color, p: &Pal) -> El {
    col()
        .key(key.to_string())
        .w_full()
        .px(16.0)
        .py(11.0)
        .gap(3.0)
        .child(label(title, 13.0, 560.0, p.label2))
        .child(text(value).font(TextStyle::new(13.5, 600.0)).color(value_color).wrap())
}

fn pill(key: &str, text_label: &str, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_string())
        .h(30.0)
        .px(12.0)
        .center()
        .radius(15.0)
        .continuous_corners()
        .fill(blue().alpha(0.14))
        .role("button")
        .label(text_label)
        .on_press(on_press)
        .child(label(text_label, 12.5, 600.0, blue()).max_lines(1))
}
