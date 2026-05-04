use sha2::{Digest, Sha256};
use uuid::Uuid;

// Represents a single MCP tool invocation before execution.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    pub operation_id: String,
    pub tool_name: String,
    pub input_json: String,
    pub timestamp: i64,
    pub agent_id: String,
}

// Represents the tool execution result captured after the call completes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolResult {
    pub operation_id: String,
    pub output_json: String,
    pub success: bool,
    pub executed_at: i64,
}

// Represents the witness inputs that will later be fed into the proving layer.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WitnessInputs {
    pub actual_tool_hash: String,
    pub actual_content_hash: String,
    pub operation_id_field: String,
    pub timestamp_field: String,
}

// Hashes a tool name with SHA-256 and returns the digest as a hex string.
pub fn hash_tool_name(tool_name: &str) -> String {
    let digest = Sha256::digest(tool_name.as_bytes());
    hex::encode(digest)
}

// Hashes arbitrary content with SHA-256 and returns the digest as a hex string.
pub fn hash_content(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    hex::encode(digest)
}

// Encodes a UUID operation id into a stable hex string suitable for circuit input.
// If parsing fails, fall back to hex-encoding the raw UTF-8 bytes so the hook
// remains non-fallible.
fn encode_operation_id_field(operation_id: &str) -> String {
    match Uuid::parse_str(operation_id) {
        Ok(uuid) => hex::encode(uuid.as_bytes()),
        Err(_) => hex::encode(operation_id.as_bytes()),
    }
}

// Encodes the timestamp as a fixed-width big-endian hex string.
fn encode_timestamp_field(timestamp: i64) -> String {
    hex::encode(timestamp.to_be_bytes())
}

// Prepares witness data for proof generation from the intercepted tool call
// and its execution result.
pub fn prepare_witness(call: &ToolCall, result: &ToolResult) -> WitnessInputs {
    WitnessInputs {
        actual_tool_hash: hash_tool_name(&call.tool_name),
        actual_content_hash: hash_content(&result.output_json),
        operation_id_field: encode_operation_id_field(&call.operation_id),
        timestamp_field: encode_timestamp_field(call.timestamp),
    }
}

// Hook interface for integrating Fides into MCP tool execution flows.
pub trait FidesHook {
    fn before_tool_call(&self, call: &ToolCall) -> Result<(), String>;
    fn after_tool_call(
        &self,
        call: &ToolCall,
        result: &ToolResult,
    ) -> Result<WitnessInputs, String>;
}

// Default hook implementation that logs tool activity and prepares witnesses.
pub struct DefaultHook;

impl FidesHook for DefaultHook {
    fn before_tool_call(&self, call: &ToolCall) -> Result<(), String> {
        println!(
            "Fides before_tool_call: tool_name={}, operation_id={}",
            call.tool_name, call.operation_id
        );
        Ok(())
    }

    fn after_tool_call(
        &self,
        call: &ToolCall,
        result: &ToolResult,
    ) -> Result<WitnessInputs, String> {
        Ok(prepare_witness(call, result))
    }
}
