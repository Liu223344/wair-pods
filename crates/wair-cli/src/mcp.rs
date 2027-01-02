use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
};
use serde_json::json;
use wair_core::control::Request;

use super::i18n::t;

#[derive(Clone)]
struct AirPods {
    tool_router: ToolRouter<Self>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Device {
    #[schemars(description = t("mcp.param.address"))]
    address: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListeningMode {
    #[schemars(description = t("mcp.param.mode"), extend("enum" = ["off", "transparency", "adaptive", "anc"]))]
    mode: String,
}

async fn call(request: Result<Request, String>) -> CallToolResult {
    let result = match request {
        Ok(request) => tokio::task::spawn_blocking(move || super::execute(request)).await.unwrap_or_else(|e| Err(e.to_string())),
        Err(message) => Err(message),
    };
    match result {
        Ok(value) => CallToolResult::structured(value),
        Err(message) => CallToolResult::structured_error(json!({"error": message})),
    }
}

#[tool_router]
impl AirPods {
    #[tool(description = t("mcp.tool.getStatus"), annotations(read_only_hint = true))]
    async fn get_status(&self) -> CallToolResult {
        call(Ok(Request::Status)).await
    }

    #[tool(description = t("mcp.tool.listDevices"), annotations(read_only_hint = true))]
    async fn list_devices(&self) -> CallToolResult {
        call(Ok(Request::Devices)).await
    }

    #[tool(description = t("mcp.tool.getBattery"), annotations(read_only_hint = true))]
    async fn get_battery(&self) -> CallToolResult {
        call(Ok(Request::Battery)).await
    }

    #[tool(description = t("mcp.tool.connect"))]
    async fn connect(&self, Parameters(device): Parameters<Device>) -> CallToolResult {
        call(super::connect(&device.address)).await
    }

    #[tool(description = t("mcp.tool.disconnect"))]
    async fn disconnect(&self) -> CallToolResult {
        call(Ok(Request::Disconnect)).await
    }

    #[tool(description = t("mcp.tool.setListeningMode"))]
    async fn set_listening_mode(&self, Parameters(input): Parameters<ListeningMode>) -> CallToolResult {
        call(super::mode(&input.mode)).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AirPods {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("super-airpods", env!("CARGO_PKG_VERSION")))
            .with_instructions(t("mcp.instructions"))
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let server = AirPods { tool_router: AirPods::tool_router() };
    server.serve(rmcp::transport::stdio()).await?.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_keeps_its_name_and_schema() {
        crate::i18n::init(Some("ja"));
        let router = AirPods::tool_router();
        let tools = router.list_all();
        let names: Vec<_> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(names, ["connect", "disconnect", "get_battery", "get_status", "list_devices", "set_listening_mode"]);
        for tool in &tools {
            assert!(tool.description.as_deref().is_some_and(|text| !text.is_empty() && !text.starts_with("mcp.")), "{}", tool.name);
            assert_eq!(tool.input_schema["type"], "object");
        }
        let connect = router.get("connect").unwrap();
        let address = &connect.input_schema["properties"]["address"];
        assert_eq!(address["description"], t("mcp.param.address"));
        let mode = router.get("set_listening_mode").unwrap();
        assert_eq!(mode.input_schema["properties"]["mode"]["description"], t("mcp.param.mode"));
        assert_eq!(mode.input_schema["properties"]["mode"]["enum"], json!(["off", "transparency", "adaptive", "anc"]));
    }
}
