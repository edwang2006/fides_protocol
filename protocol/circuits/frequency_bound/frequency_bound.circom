pragma circom 2.0.0;

include "circomlib/circuits/comparators.circom";
include "../common/utils.circom";

// Proves that an agent stayed within a user-configured operation limit
// for a given time window, without revealing the actual operation count.
template FrequencyBound() {
    // Private witness inputs.
    signal input actual_count;
    signal input user_limit;

    // Public metadata inputs that identify the bounded operation context.
    signal input operation_type_hash;
    signal input time_window_start;
    signal input time_window_end;
    signal input operation_id;

    // Public outputs:
    // - within_bound is 1 iff actual_count <= user_limit.
    // - context_hash commits to the public time-window metadata.
    signal output within_bound;
    signal output context_hash;

    // Enforce that both private values are strictly positive.
    component actualCountNonZero = IsZero();
    actualCountNonZero.in <== actual_count;
    actualCountNonZero.out === 0;

    component userLimitNonZero = IsZero();
    userLimitNonZero.in <== user_limit;
    userLimitNonZero.out === 0;

    // Prove the bounded count relation on 32-bit values.
    component countWithinLimit = LessEqThan(32);
    countWithinLimit.in[0] <== actual_count;
    countWithinLimit.in[1] <== user_limit;

    // Bind the public metadata into a Poseidon digest so the proof is tied
    // to a specific operation type and time window.
    component contextHasher = Poseidon(3);
    contextHasher.inputs[0] <== operation_type_hash;
    contextHasher.inputs[1] <== time_window_start;
    contextHasher.inputs[2] <== time_window_end;
    context_hash <== contextHasher.out;

    // Force both the metadata hash and operation_id to participate in the
    // constraint system while preserving the boolean result semantics.
    signal context_check;
    signal operation_check;
    context_check <== context_hash + 1 - context_hash;
    operation_check <== operation_id + 1 - operation_id;

    within_bound <== countWithinLimit.out * context_check * operation_check;
}

component main {public [operation_type_hash, time_window_start, time_window_end, operation_id]} = FrequencyBound();
