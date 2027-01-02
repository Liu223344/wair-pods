//! Per-device local wear totals. Only the snapshot worker advances the counter.
use super::{El, State, Tx, col, el, icon, label, row, surface, t, ui};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};
use wair_core::{
    device::{DeviceState, EarStatus},
    settings::{SettingsStore, write_atomic},
};
use wair_win::heart_window::local_stamp;

#[derive(Default, Clone, Debug)]
pub struct Summary {
    pub worn: Option<bool>,
    days: [(u32, u64); 7],
    session: u64,
}

impl Summary {
    pub fn from_state(st: &DeviceState) -> Self {
        // No display-only carry-over. Max reports a primary ear without L/R mapping.
        let ears = [st.primary_ear, st.secondary_ear];
        let worn = if st.ear_detection() == Some(false) {
            None
        } else if ears.contains(&Some(EarStatus::InEar)) {
            Some(true)
        } else if ears
            .iter()
            .any(|ear| matches!(ear, Some(EarStatus::OutOfEar | EarStatus::InCase | EarStatus::Disconnected)))
        {
            Some(false)
        } else {
            None
        };
        Self { worn, ..Default::default() }
    }
}

fn yesterday(date: u32) -> u32 {
    if date % 100 > 1 {
        return date - 1;
    }
    let (y, m) = (date / 10000, date / 100 % 100);
    if m == 1 {
        return (y - 1) * 10000 + 1231;
    }
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    date - 101
        + match m - 1 {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
}

#[derive(Default)]
pub struct Tracker {
    address: Option<u64>,
    file: Option<PathBuf>,
    totals: BTreeMap<u32, u64>,
    active: Option<Instant>,
    session: Duration,
    saved: Option<Instant>,
    dirty: bool,
}

impl Tracker {
    fn save(&mut self, now: Instant) {
        if !self.dirty {
            return;
        }
        self.saved = Some(now);
        let Some(file) = &self.file else { return };
        match write_atomic(file, &serde_json::to_vec(&self.totals).unwrap()) {
            Ok(()) => self.dirty = false,
            Err(e) => log::warn!("wear history: {e}"),
        }
    }

    fn advance(&mut self, now: Instant, date: u32, second: u32) {
        let Some(last) = self.active.replace(now) else { return };
        let delta = now.saturating_duration_since(last);
        if delta > Duration::from_secs(90) {
            self.session = Duration::ZERO;
            return;
        }
        // Accumulate fractional seconds across high-frequency sensor notifications.
        let before = self.session.as_secs();
        self.session += delta;
        let seconds = self.session.as_secs() - before;
        if seconds == 0 {
            return;
        }
        let today = seconds.min(u64::from(second));
        for (day, add) in [(yesterday(date), seconds - today), (date, today)] {
            if add > 0 {
                let count = self.totals.entry(day).or_default();
                *count = count.saturating_add(add).min(90000);
            }
        }
        self.dirty = true;
    }

    pub fn update(&mut self, address: Option<u64>, summary: &mut Summary) -> Option<Instant> {
        let (date, second) = local_stamp();
        self.observe(address, summary, Instant::now(), date, second)
    }

    fn observe(
        &mut self,
        address: Option<u64>,
        summary: &mut Summary,
        now: Instant,
        date: u32,
        second: u32,
    ) -> Option<Instant> {
        let running = address.is_some() && summary.worn == Some(true);
        if self.active.is_some() {
            self.advance(now, date, second);
        }
        if self.address != address || !running {
            if self.active.take().is_some() {
                self.save(now);
            }
            self.session = Duration::ZERO;
        }
        if self.address != address {
            let file = address
                .and_then(|a| SettingsStore::default_dir().map(|d| d.join(format!("Super-AirPods/wear/{a:012x}.json"))));
            let totals = file
                .as_ref()
                .and_then(|p| fs::read(p).ok())
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            *self = Self { address, file, totals, ..Default::default() };
        }
        address?;
        if running {
            self.active = Some(now);
        }
        let mut day = date;
        for item in &mut summary.days {
            *item = (day, self.totals.get(&day).copied().unwrap_or(0).min(90000));
            day = yesterday(day);
        }
        self.totals.retain(|&d, _| d > day && d <= date);
        summary.session = self.session.as_secs();
        if self.saved.is_none_or(|t| now.duration_since(t) >= Duration::from_secs(60)) {
            self.save(now);
        }
        let midnight = 86400 - second;
        Some(now + Duration::from_secs(if running { midnight.min(30) } else { midnight }.into()))
    }
}

fn duration(sec: u64) -> String {
    if sec < 60 {
        return super::tf("wear.seconds", &[("n", &sec.to_string())]);
    }
    let mut parts = Vec::new();
    for (key, n) in [("battery.hours", sec / 3600), ("battery.minutes", sec / 60 % 60)] {
        if n > 0 {
            parts.push(super::tf(key, &[("n", &n.to_string())]));
        }
    }
    parts.join(" ")
}

pub fn panel(s: &State, stats: &Summary, p: &ui::Pal) -> El {
    const KEY: &str = "wear";
    let open = s.open_settings.contains(KEY);
    let today = stats.days[0].1;
    let value = if today == 0 && stats.worn.is_none() { "—".into() } else { duration(today) };
    let title = t("wear.today");
    let header = row()
        .key(KEY)
        .w_full()
        .h(38.)
        .px(14.)
        .center_y()
        .gap(7.)
        .role("button")
        .label(format!("{title} {value}"))
        .hover_fill(ui::shade(0.04))
        .on_press(|s: &mut State, tx: &mut Tx| {
            tx.instant();
            if !s.open_settings.remove(KEY) {
                s.open_settings.insert(KEY);
            }
        })
        .child(label(&title, 14., 600., p.ink).grow(1.).min_w(0.))
        .child(label(&value, 13., 600., if stats.worn == Some(true) { ui::blue() } else { p.label2 }))
        .child(icon(if open { &ui::COLLAPSE } else { &ui::EXPAND }, 14.).color(p.label2));
    let panel = surface(col().key("wear-panel").w_full(), 14., p).child(header);
    if !open {
        return panel;
    }
    let mut body = col().w_full().px(14.).pb(12.).gap(8.);
    let line = |name: &str, value: String| {
        row().w_full().center_y().child(label(&t(name), 12., 500., p.label2).grow(1.)).child(label(&value, 13., 600., p.ink))
    };
    if stats.worn == Some(true) {
        body = body.child(line("wear.session", duration(stats.session)));
    }
    if stats.worn.is_none() {
        body = body.child(label(&t("wear.unknown"), 12., 500., p.label2).wrap().w_full());
    }
    body = body.child(line("wear.week", duration(stats.days.iter().map(|x| x.1).sum())));
    let max = stats.days.iter().map(|x| x.1).max().unwrap_or(0).max(1);
    let mut chart = row().w_full().gap(3.);
    for &(d, sec) in stats.days.iter().rev() {
        let height = 54. * sec as f32 / max as f32;
        let words = if sec == 0 {
            "–".into()
        } else if sec < 60 {
            "<1m".into()
        } else {
            format!("{}:{:02}", sec / 3600, sec / 60 % 60)
        };
        let color = if d == stats.days[0].0 { ui::blue() } else { ui::blue().alpha(0.48) };
        chart = chart.child(
            col()
                .key(format!("wear-{d}"))
                .grow(1.)
                .w(0.)
                .items_center()
                .gap(5.)
                .child(label(&words, 10., 500., p.label2))
                .child(
                    col()
                        .size(16., 54.)
                        .radius(4.)
                        .fill(p.sep)
                        .child(el().grow(1.))
                        .child(el().w_full().h(height).radius(4.).fill(color)),
                )
                .child(label(&format!("{:02}/{:02}", d / 100 % 100, d % 100), 10., 500., p.label2)),
        );
    }
    panel.child(body.child(chart))
}

pub(super) fn demo() -> Summary {
    let mut day = local_stamp().0;
    let days = [7380, 3600, 0, 12240, 5320, 10800, 960].map(|sec| {
        let d = day;
        day = yesterday(day);
        (d, sec)
    });
    Summary { worn: Some(true), days, session: 1620 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fresh_reports_count() {
        let new = || DeviceState::new(Default::default(), Default::default(), Default::default());
        let mut st = new();
        assert_eq!(Summary::from_state(&st).worn, None);
        st.primary_ear = Some(EarStatus::OutOfEar);
        assert_eq!(Summary::from_state(&st).worn, Some(false));
        st.secondary_ear = Some(EarStatus::InEar);
        assert_eq!(Summary::from_state(&st).worn, Some(true));
        st.primary_ear = Some(EarStatus::InEar);
        assert_eq!(Summary::from_state(&st).worn, Some(true));
        let mut next = new();
        next.carry_over(st);
        assert_eq!(Summary::from_state(&next).worn, None);
    }

    #[test]
    fn midnight_splits_without_resetting_session() {
        assert_eq!(yesterday(20240301), 20240229);
        assert_eq!(yesterday(21000301), 21000228);
        let mut tracker = Tracker { address: Some(1), ..Default::default() };
        let mut s = Summary { worn: Some(true), ..Default::default() };
        let start = Instant::now();
        tracker.observe(Some(1), &mut s, start, 20261231, 86390);
        tracker.observe(Some(1), &mut s, start + Duration::from_secs(15), 20270101, 5);
        assert_eq!(s.session, 15);
        assert_eq!(s.days[..2], [(20270101, 5), (20261231, 10)]);
    }

    #[test]
    fn fractional_updates_pause_and_reconnect() {
        let path = std::env::temp_dir().join(format!("wear-test-{}.json", std::process::id()));
        let mut tracker = Tracker { address: Some(1), file: Some(path.clone()), ..Default::default() };
        let mut s = Summary { worn: Some(true), ..Default::default() };
        let start = Instant::now();
        for n in 0..=10 {
            tracker.observe(Some(1), &mut s, start + Duration::from_millis(n * 100), 20270102, 100);
        }
        assert_eq!(s.session, 1);
        for (sec, worn) in [(200, Some(true)), (203, None), (230, Some(true))] {
            s.worn = worn;
            tracker.observe(Some(1), &mut s, start + Duration::from_secs(sec), 20270102, 100 + sec as u32);
        }
        assert_eq!(s.session, 0);
        assert_eq!(s.days[0].1, 4);
        tracker.observe(None, &mut s, start + Duration::from_secs(235), 20270102, 335);
        let saved: BTreeMap<u32, u64> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(saved[&20270102], 9);
        assert!(tracker.active.is_none());
    }
}
