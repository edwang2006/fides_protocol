pragma circom 2.0.0;

include "circomlib/circuits/poseidon.circom";
include "circomlib/circuits/mux1.circom";

// Constrains an input signal to be a boolean value.
template BoolCheck() {
    signal input in;

    in * (in - 1) === 0;
}

// Thin wrapper around Poseidon with exactly two inputs.
template HashTwo() {
    signal input left;
    signal input right;
    signal output out;

    component hasher = Poseidon(2);
    hasher.inputs[0] <== left;
    hasher.inputs[1] <== right;

    out <== hasher.out;
}

// Computes a Merkle root from a leaf and its authentication path.
// `indices[i]` indicates whether the current node is the left child (0)
// or the right child (1) at each level.
template MerkleInclusionProof(depth) {
    signal input leaf;
    signal input path[depth];
    signal input indices[depth];
    signal output root;

    signal levelHash[depth + 1];
    signal left[depth];
    signal right[depth];
    
    component bit[depth];
    component hasher[depth];

    levelHash[0] <== leaf;

    for (var i = 0; i < depth; i++) {
        bit[i] = BoolCheck();
        bit[i].in <== indices[i];

        left[i] <== levelHash[i] + indices[i] * (path[i] - levelHash[i]);
        right[i] <== path[i] + indices[i] * (levelHash[i] - path[i]);

        hasher[i] = HashTwo();
        hasher[i].left <== left[i];
        hasher[i].right <== right[i];

        levelHash[i + 1] <== hasher[i].out;
    }

    root <== levelHash[depth];
}
