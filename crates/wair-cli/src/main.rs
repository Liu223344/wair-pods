#![forbid(unsafe_code)]

mod i18n;
mod mcp;

use std::process::ExitCode;
use wair_core::control::{Reply, Request};
use wair_core::mac;

use i18n::{t, tf};

fn help() -> String {
    [
        t("cli.help.title"),
        String::new(),
        t("cli.help.usage"),
        t("cli.help.status"),
        t("cli.help.devices"),
        t("cli.help.battery"),
        t("cli.help.connect"),
        t("cli.help.disconnect"),
        t("cli.help.mode"),
        t("cli.help.mcp"),
        t("cli.help.lang"),
        t("cli.help.version"),
        t("cli.help.help"),
        String::new(),
        t("cli.help.json"),
    ]
    .join("\n")
}

fn connect(address: &str) -> Result<Request, String> {
    let address = mac::parse(address).ok_or_else(|| t("cli.err.address"))?;
    Ok(Request::Connect { address })
}

fn mode(value: &str) -> Result<Request, String> {
    let mode = value.parse().map_err(|_| t("cli.err.mode"))?;
    Ok(Request::SetListeningMode { mode })
}

fn parse(args: &[&str]) -> Result<Request, String> {
    match args {
        ["status"] => Ok(Request::Status),
        ["devices"] => Ok(Request::Devices),
        ["battery"] => Ok(Request::Battery),
        ["connect", address] => connect(address),
        ["disconnect"] => Ok(Request::Disconnect),
        ["mode", value] => mode(value),
        _ => Err(t("cli.err.invalid")),
    }
}

fn execute(request: Request) -> Reply {
    let bytes = serde_json::to_vec(&request).map_err(|e| e.to_string())?;
    let response = wair_win::pipe::tray::request(&bytes).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => t("cli.err.notRunning"),
        _ => tf("cli.err.pipe", &[("error", &e.to_string())]),
    })?;
    let reply: Reply = serde_json::from_slice(&response)
        .map_err(|error| tf("cli.err.badResponse", &[("error", &error.to_string())]))?;
    reply.map_err(|message| t(&message))
}

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args().skip(1).collect();
    let mut args: Vec<_> = raw.iter().map(String::as_str).collect();
    let lang = args.iter().position(|arg| *arg == "--lang").and_then(|index| {
        let code = args.get(index + 1)?.trim();
        if code.is_empty() || code.starts_with('-') {
            return None;
        }
        args.drain(index..=index + 1);
        Some(code)
    });
    i18n::init(lang);
    let result = match args.as_slice() {
        [] | ["-h" | "--help" | "help"] => Ok(println!("{}", help())),
        ["-V" | "--version"] => Ok(println!("wair-cli {}", env!("CARGO_PKG_VERSION"))),
        ["mcp"] => mcp::run().map_err(|e| e.to_string()),
        args => match parse(args) {
            Ok(request) => execute(request).map(|value| println!("{value}")),
            Err(message) => {
                eprintln!("{message}");
                return ExitCode::from(2);
            }
        },
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wair_core::device::ListeningMode;

    #[test]
    fn commands_validate_before_contacting_the_tray() {
        let address = 0xAABBCCDDEEFF;
        assert_eq!(parse(&["connect", &mac::format(address)]), Ok(Request::Connect { address }));
        for name in ["ANC", "noiseCancellation", "noise-cancellation"] {
            assert_eq!(parse(&["mode", name]), Ok(Request::SetListeningMode { mode: ListeningMode::NoiseCancellation }));
        }
        assert!(parse(&["mode", "unknown"]).is_err());
        assert!(parse(&["connect", "0011"]).is_err());
        assert!(parse(&["disconnect", "ignored"]).is_err());
    }
}
