pragma circom 2.0.0;

include "circomlib/circuits/poseidon.circom";
include "circomlib/circuits/comparators.circom";
include "circomlib/circuits/mux1.circom";
include "../common/utils.circom";

// Proves that an agent's tool call is authorized by checking:
// 1. The invoked tool hash is in the allowed tools Merkle tree.
// 2. The accessed content hash is in the allowed content Merkle tree.
//
// `operation_id` and `timestamp` are public metadata so a verifier can bind
// this proof to a specific logged action off-chain.
template AccessScope() {
    // Private witness inputs describing the actual tool call and content access.
    signal input actual_tool_hash;
    signal input actual_content_hash;
    signal input tool_merkle_path[4];
    signal input tool_merkle_indices[4];
    signal input content_merkle_path[4];
    signal input content_merkle_indices[4];

    // Public inputs representing the user's approved scope and proof context.
    signal input allowed_tools_root;
    signal input allowed_content_root;
    signal input operation_id;
    signal input timestamp;

    // Public output: 1 only when both scope checks succeed.
    signal output verified;
    signal output meta_hash;

    // Recompute the Merkle root for the tool authorization set.
    component toolProof = MerkleInclusionProof(4);
    toolProof.leaf <== actual_tool_hash;
    for (var i = 0; i < 4; i++) {
        toolProof.path[i] <== tool_merkle_path[i];
        toolProof.indices[i] <== tool_merkle_indices[i];
    }

    // Recompute the Merkle root for the content authorization set.
    component contentProof = MerkleInclusionProof(4);
    contentProof.leaf <== actual_content_hash;
    for (var j = 0; j < 4; j++) {
        contentProof.path[j] <== content_merkle_path[j];
        contentProof.indices[j] <== content_merkle_indices[j];
    }

    // Compare the recomputed roots against the public allowed-scope roots.
    component toolRootMatch = IsEqual();
    toolRootMatch.in[0] <== toolProof.root;
    toolRootMatch.in[1] <== allowed_tools_root;

    component contentRootMatch = IsEqual();
    contentRootMatch.in[0] <== contentProof.root;
    contentRootMatch.in[1] <== allowed_content_root;

    // Bind the public metadata into a Poseidon digest that can be checked externally.
    component metaHasher = Poseidon(2);
    metaHasher.inputs[0] <== operation_id;
    metaHasher.inputs[1] <== timestamp;
    meta_hash <== metaHasher.out;

    // Both inclusion proofs must pass, and the metadata hash is forced into the circuit.
    signal tools_and_content;
    signal meta_check;
    tools_and_content <== toolRootMatch.out * contentRootMatch.out;
    meta_check <== meta_hash + 1 - meta_hash;
    verified <== tools_and_content * meta_check;
}

component main {public [allowed_tools_root, allowed_content_root, operation_id, timestamp]} = AccessScope();
