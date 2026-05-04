use num_bigint::BigUint;
use num_traits::Num;

use crate::hook::WitnessInputs;

// BN128 is the scalar field used by Circom/snarkjs on the BN254 curve.
// Any large integer provided to the circuit must be reduced modulo this value
// to become a valid field element.
const BN128_FIELD_MODULUS: &str =
    "21888242871839275222246405745257275088548364400416034343698204186575808495617";

// Full witness payload for the access_scope circuit.
// snarkjs expects field elements to be provided as decimal strings, so every
// field in this struct is string-encoded even when it originated as hex.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CircuitInputs {
    pub actual_tool_hash: String,
    pub actual_content_hash: String,
    pub tool_merkle_path: Vec<String>,
    pub tool_merkle_indices: Vec<String>,
    pub content_merkle_path: Vec<String>,
    pub content_merkle_indices: Vec<String>,
    pub allowed_tools_root: String,
    pub allowed_content_root: String,
    pub operation_id: String,
    pub timestamp: String,
}

// Converts a hex string into a BN128 field element by parsing the bytes as a
// big-endian integer and reducing it modulo the circuit field modulus.
pub fn hex_to_field_element(hex: &str) -> String {
    let normalized = hex.strip_prefix("0x").unwrap_or(hex);
    let value = BigUint::from_str_radix(normalized, 16).unwrap_or_else(|_| BigUint::default());
    let modulus =
        BigUint::from_str_radix(BN128_FIELD_MODULUS, 10).expect("BN128 modulus must be valid");

    (value % modulus).to_str_radix(10)
}

// Builds the full access_scope witness object expected by snarkjs by converting
// all hex-encoded values into decimal BN128 field elements.
pub fn build_circuit_inputs(
    witness: &WitnessInputs,
    allowed_tools_root: &str,
    allowed_content_root: &str,
    tool_merkle_path: Vec<String>,
    tool_merkle_indices: Vec<String>,
    content_merkle_path: Vec<String>,
    content_merkle_indices: Vec<String>,
) -> CircuitInputs {
    CircuitInputs {
        actual_tool_hash: hex_to_field_element(&witness.actual_tool_hash),
        actual_content_hash: hex_to_field_element(&witness.actual_content_hash),
        tool_merkle_path: tool_merkle_path
            .into_iter()
            .map(|value| hex_to_field_element(&value))
            .collect(),
        tool_merkle_indices,
        content_merkle_path: content_merkle_path
            .into_iter()
            .map(|value| hex_to_field_element(&value))
            .collect(),
        content_merkle_indices,
        allowed_tools_root: hex_to_field_element(allowed_tools_root),
        allowed_content_root: hex_to_field_element(allowed_content_root),
        operation_id: hex_to_field_element(&witness.operation_id_field),
        timestamp: hex_to_field_element(&witness.timestamp_field),
    }
}

// Serializes the witness payload into pretty-printed JSON for snarkjs.
pub fn export_witness_json(inputs: &CircuitInputs) -> Result<String, String> {
    serde_json::to_string_pretty(inputs).map_err(|err| err.to_string())
}
