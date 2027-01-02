//! Commands from wair-cli. Keep the tray snapshot thread free of pipe I/O and device writes.
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};
use wair_core::control::{Reply, Request};
use wair_core::{mac, settings::Capabilities};

use super::state_json;
use crate::backend::{Conn, Core, Snapshot};
use crate::hotkeys;

pub fn start_control(core: &'static Arc<Core>) {
    let latest = Arc::new(Mutex::new(None));
    let sink = latest.clone();
    core.subscribe(move |snap| {
        // Keep just the state used by the external interface.
        let state = Snapshot {
            pairs: snap.pairs.clone(),
            attached: snap.attached,
            live: snap.live.clone(),
            service: snap.service.clone(),
            ..Snapshot::default()
        };
        *sink.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(state));
    });
    let started = thread::Builder::new().name("tray-control".into()).spawn(move || {
        let result = wair_win::pipe::tray::serve(|message| {
            let snap = latest.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let reply = serde_json::from_slice(message).map_err(|e| e.to_string()).and_then(|request| {
                let snap = snap.as_deref().ok_or("cli.err.starting")?;
                handle(core, snap, request)
            });
            serde_json::to_vec(&reply).expect("JSON reply")
        });
        if let Err(e) = result {
            log::warn!("tray control stopped: {e}");
        }
    });
    if let Err(e) = started {
        log::warn!("cannot start tray control: {e}");
    }
}

fn status(snap: &Snapshot, battery_only: bool) -> Value {
    let mut state = state_json(snap);
    if state["connected"] != true {
        return state;
    }
    if battery_only {
        state = json!({"connected": true, "battery": state["battery"], "charging": state["charging"]});
    }
    state["address"] = json!(snap.attached.map(mac::format));
    state["batteryCached"] = json!(snap.live.as_ref().is_some_and(|l| l.battery_cached));
    state["limited"] = json!(snap.limited());
    state
}

fn devices(snap: &Snapshot) -> Value {
    let devices: Vec<_> = snap
        .pairs
        .iter()
        .map(|pair| {
            let connection = match pair.conn {
                Conn::Connected => "connected",
                Conn::Connecting => "connecting",
                Conn::Reconnecting => "reconnecting",
                Conn::NotConnected => "notConnected",
                Conn::Elsewhere => "elsewhere",
                Conn::AttachFailed => "attachFailed",
            };
            json!({"address": mac::format(pair.address), "name": pair.name, "model": pair.model.name,
            "connection": connection, "active": snap.attached == Some(pair.address)})
        })
        .collect();
    json!({"devices": devices})
}

fn handle(core: &Arc<Core>, snap: &Snapshot, request: Request) -> Reply {
    match request {
        Request::Status => Ok(status(snap, false)),
        Request::Devices => Ok(devices(snap)),
        Request::Battery => Ok(status(snap, true)),
        Request::Connect { address } => {
            let pair = snap.pair(address).ok_or("cli.err.unknownAddress")?;
            if matches!(pair.conn, Conn::Connected | Conn::Connecting) {
                return Err("cli.err.alreadyConnected".into());
            }
            core.connect(address);
            Ok(json!({"requested": "connect", "address": mac::format(address)}))
        }
        Request::Disconnect => {
            let address = snap.attached.ok_or("cli.err.notConnected")?;
            core.disconnect(address);
            Ok(json!({"requested": "disconnect", "address": mac::format(address)}))
        }
        Request::SetListeningMode { mode } => {
            if snap.limited() {
                return Err("osd.limited".into());
            }
            let session = core.session().filter(|session| snap.attached == Some(session.address())).ok_or("cli.err.noSession")?;
            {
                let state = session.state();
                if !state.capabilities().has(Capabilities::LISTENING_MODE) || !hotkeys::allowed(&state, mode) {
                    return Err("cli.err.modeUnavailable".into());
                }
                if let Some(reason) = hotkeys::noise_blocked(&state, mode) {
                    return Err(reason.into());
                }
            }
            let sent = session.set_listening_mode(mode);
            core.mark();
            if !sent {
                return Err("toast.noResponse".into());
            }
            Ok(json!({"requested": "setListeningMode", "mode": mode, "address": mac::format(session.address())}))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_and_devices_agree_with_the_active_pair() {
        let mut snap = crate::demo_state().snap;
        let battery = status(&snap, true);
        assert_eq!(battery["address"], devices(&snap)["devices"][0]["address"]);
        assert_eq!(battery["battery"]["left"], 85);
        assert_eq!(battery["charging"]["case"], true);
        assert!(battery.get("heartRate").is_none());
        assert_eq!(status(&snap, false)["listeningMode"], "adaptive");
        snap.attached = None;
        assert_eq!(status(&snap, true)["connected"], false);
        assert!(status(&snap, true).get("battery").is_none());
    }
}
