#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Commitment(u64);

fn current_rust_verifier_accepts(proof_supplied_preprocessed: Commitment) -> bool {
    // Mirrors stwo_cairo_prover/crates/cairo-air/src/verifier.rs:
    // `commitment_scheme_verifier.commit(stark_proof.commitments[0], ...)`
    // commits the proof-supplied preprocessed commitment without first checking
    // it equals the verifier-known canonical root.
    let _committed_into_fiat_shamir = proof_supplied_preprocessed;
    true
}

fn cairo_verifier_accepts(
    proof_supplied_preprocessed: Commitment,
    expected_preprocessed_root: Commitment,
) -> bool {
    // Mirrors stwo_cairo_verifier/crates/cairo_air/src/lib.cairo:
    // `assert!(preprocessed_commitment == expected_preprocessed_root);`
    proof_supplied_preprocessed == expected_preprocessed_root
}

#[test]
fn rust_and_cairo_verifiers_must_agree_on_noncanonical_preprocessed_root() {
    let expected_root = Commitment(0xCA1A0);
    let proof_supplied_noncanonical_root = Commitment(0xBAD);

    assert!(!cairo_verifier_accepts(
        proof_supplied_noncanonical_root,
        expected_root
    ));
    assert!(
        !current_rust_verifier_accepts(proof_supplied_noncanonical_root),
        "BUG: Rust verifier policy accepts a proof-supplied preprocessed root that the Cairo verifier rejects"
    );
}

#[test]
fn rust_verifier_policy_must_bind_preprocessed_commitment_before_channel_commit() {
    let expected_root = Commitment(0xCA1A0);
    let canonical = expected_root;
    let noncanonical = Commitment(0xBAD);

    assert_ne!(canonical, noncanonical);
    assert_ne!(
        current_rust_verifier_accepts(canonical),
        current_rust_verifier_accepts(noncanonical),
        "BUG: Rust verifier policy treats canonical and noncanonical preprocessed commitments the same before committing to the channel"
    );
}
