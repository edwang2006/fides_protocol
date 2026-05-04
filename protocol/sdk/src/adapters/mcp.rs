use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::hook::{DefaultHook, FidesHook, ToolCall, ToolResult, WitnessInputs};

// Represents an incoming MCP JSON-RPC tool call request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCallRequest {
    pub method: String,
    pub id: String,
    pub params: McpToolCallParams,
}

// Represents the MCP request payload containing the tool name and arguments.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCallParams {
    pub name: String,
    pub arguments: Value,
}

// Represents the MCP JSON-RPC response returned after tool execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCallResponse {
    pub id: String,
    pub result: Value,
    pub is_error: bool,
}

// Converts an MCP tool call request into the internal ToolCall format used by Fides.
pub fn mcp_request_to_tool_call(request: &McpToolCallRequest, agent_id: &str) -> ToolCall {
    ToolCall {
        operation_id: Uuid::new_v4().to_string(),
        tool_name: request.params.name.clone(),
        input_json: serde_json::to_string(&request.params.arguments)
            .unwrap_or_else(|_| "null".to_string()),
        timestamp: Utc::now().timestamp(),
        agent_id: agent_id.to_string(),
    }
}

// Converts an MCP tool call response into the internal ToolResult format.
pub fn mcp_response_to_tool_result(
    response: &McpToolCallResponse,
    operation_id: &str,
) -> ToolResult {
    ToolResult {
        operation_id: operation_id.to_string(),
        output_json: serde_json::to_string(&response.result).unwrap_or_else(|_| "null".to_string()),
        success: !response.is_error,
        executed_at: Utc::now().timestamp(),
    }
}

// Adapter that bridges MCP requests and responses into the standard Fides hook pipeline.
pub struct McpAdapter {
    pub hook: DefaultHook,
}

impl McpAdapter {
    // Constructs a new MCP adapter backed by the default Fides hook implementation.
    pub fn new() -> Self {
        Self { hook: DefaultHook }
    }

    // Runs the full Fides hook lifecycle for an MCP tool invocation and returns witness data.
    pub fn process_call(
        &self,
        request: &McpToolCallRequest,
        response: &McpToolCallResponse,
        agent_id: &str,
    ) -> Result<WitnessInputs, String> {
        let call = mcp_request_to_tool_call(request, agent_id);
        self.hook.before_tool_call(&call)?;

        let result = mcp_response_to_tool_result(response, &call.operation_id);
        self.hook.after_tool_call(&call, &result)
    }
}
