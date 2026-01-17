use log::info;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

use crate::mcp::tools::{ShowUserInterfaceRequest, TemplateType, UserInterfaceResponse};
use crate::server;
use crate::templates;
use crate::window;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
}

impl JsonRpcResponse {
    fn success(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: Some(result),
            error: None,
        }
    }

    fn error(id: Value, code: i32, message: String) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message,
                data: None,
            }),
        }
    }
}

/// Run the MCP server using stdio
pub async fn run_mcp_server() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut reader = tokio::io::BufReader::new(stdin);

    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;

        if bytes_read == 0 {
            // EOF
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let response =
                    JsonRpcResponse::error(Value::Null, -32700, format!("Parse error: {}", e));
                let response_str = serde_json::to_string(&response)? + "\n";
                stdout.write_all(response_str.as_bytes()).await?;
                stdout.flush().await?;
                continue;
            }
        };

        let response = handle_request(request).await;

        let response_str = serde_json::to_string(&response)? + "\n";
        stdout.write_all(response_str.as_bytes()).await?;
        stdout.flush().await?;
    }

    Ok(())
}

async fn handle_request(request: JsonRpcRequest) -> JsonRpcResponse {
    let id = request.id.clone().unwrap_or(Value::Null);

    match request.method.as_str() {
        "initialize" => {
            info!("MCP initialize request received");
            JsonRpcResponse::success(
                id,
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "claude-forma",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            )
        }

        "initialized" => {
            info!("MCP initialized notification received");
            // This is a notification, but we'll respond anyway
            JsonRpcResponse::success(id, json!({}))
        }

        "tools/list" => {
            info!("MCP tools/list request received");
            JsonRpcResponse::success(
                id,
                json!({
                    "tools": [
                        {
                            "name": "show_user_interface",
                            "description": "Display an interactive HTML interface to get user input. Use template='plan_editor' for plan review with Google Docs-style commenting, or template='custom' with custom_html for any custom UI. For custom template: You have FULL control - use any HTML, CSS, inline styles, and JavaScript. Call claudeFormaSubmit(data) to return data to Claude, or claudeFormaCancel() to cancel. Create beautiful, interactive UIs with animations, custom styling, and rich interactions.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "template": {
                                        "type": "string",
                                        "enum": ["plan_editor", "custom"],
                                        "description": "Template type: 'plan_editor' or 'custom'"
                                    },
                                    "title": {
                                        "type": "string",
                                        "description": "Title for the interface window"
                                    },
                                    "data": {
                                        "type": "object",
                                        "description": "Data for plan_editor template",
                                        "properties": {
                                            "plan_content": {
                                                "type": "string",
                                                "description": "The plan content to display"
                                            },
                                            "existing_comments": {
                                                "type": "array",
                                                "description": "Existing comments to show"
                                            }
                                        }
                                    },
                                    "custom_html": {
                                        "type": "string",
                                        "description": "Full HTML content with complete control - include <style>, <script>, any elements. Call claudeFormaSubmit(data) to return JSON data, claudeFormaCancel() to cancel. Create rich interactive UIs!"
                                    },
                                    "timeout_seconds": {
                                        "type": "integer",
                                        "description": "Timeout in seconds (default: 300)",
                                        "default": 300
                                    }
                                },
                                "required": ["template", "title"]
                            }
                        }
                    ]
                }),
            )
        }

        "tools/call" => {
            info!("MCP tools/call request received");
            let params = request.params.unwrap_or(json!({}));
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));

            match tool_name {
                "show_user_interface" => {
                    let request_result: Result<ShowUserInterfaceRequest, _> =
                        serde_json::from_value(arguments);

                    match request_result {
                        Ok(ui_request) => {
                            let result = execute_show_user_interface(ui_request).await;
                            let result_json = serde_json::to_value(&result).unwrap_or(json!({}));

                            JsonRpcResponse::success(
                                id,
                                json!({
                                    "content": [
                                        {
                                            "type": "text",
                                            "text": serde_json::to_string_pretty(&result_json).unwrap_or_default()
                                        }
                                    ]
                                }),
                            )
                        }
                        Err(e) => {
                            JsonRpcResponse::error(id, -32602, format!("Invalid parameters: {}", e))
                        }
                    }
                }
                _ => JsonRpcResponse::error(id, -32601, format!("Unknown tool: {}", tool_name)),
            }
        }

        _ => {
            info!("Unknown method: {}", request.method);
            JsonRpcResponse::error(id, -32601, format!("Method not found: {}", request.method))
        }
    }
}

async fn execute_show_user_interface(request: ShowUserInterfaceRequest) -> UserInterfaceResponse {
    // 1. Capture current window
    let window_info = match window::get_window_info() {
        Ok(w) => w,
        Err(e) => {
            return UserInterfaceResponse::error(format!("Failed to capture window: {}", e));
        }
    };

    info!(
        "Captured window: App='{}', Title='{}'",
        window_info.app_name, window_info.title
    );

    // 2. Generate HTML based on template
    let html_content = match request.template {
        TemplateType::PlanEditor => {
            let data = match request.data {
                Some(d) => d,
                None => {
                    return UserInterfaceResponse::error(
                        "data is required for plan_editor template".to_string(),
                    );
                }
            };
            templates::plan_editor::generate_html(
                &request.title,
                &data.plan_content,
                &data.existing_comments,
            )
        }
        TemplateType::Custom => {
            let html = match request.custom_html {
                Some(h) => h,
                None => {
                    return UserInterfaceResponse::error(
                        "custom_html is required for custom template".to_string(),
                    );
                }
            };
            templates::sanitizer::wrap_custom_html(&request.title, &html)
        }
    };

    // 3. Start server and wait for response
    match server::serve_and_wait(window_info, html_content, request.timeout_seconds).await {
        Ok(response) => response,
        Err(e) => UserInterfaceResponse::error(e),
    }
}
