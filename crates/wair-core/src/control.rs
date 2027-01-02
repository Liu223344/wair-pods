//! Local control protocol between the CLI (including MCP) and the tray app.
use crate::device::ListeningMode;

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Status,
    Devices,
    Battery,
    Connect { address: u64 },
    Disconnect,
    SetListeningMode { mode: ListeningMode },
}

pub type Reply = Result<serde_json::Value, String>;
