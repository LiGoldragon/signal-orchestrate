//! The greeting and the type digests of signal-orchestrate, pinned.
//!
//! The values are those at this version, 7.1.2, on Signal 18.0.0 and Ethos Zero
//! 52.0.1. A change to `signal.ethos` moves them, and so does a change of
//! Signal's digest: move them knowingly, and say so in `UPGRADES.md`. A peer
//! greeting with another value is refused.

use signal::{ContractDigest, Contracted, Greeting, Handshake};
use signal_orchestrate::{Input, Output};

/// `<Input as Greeting>::GREETING` at 7.1.2.
const GREETING: ContractDigest = ContractDigest(-6797987397193072314);
/// `<Input as Contracted>::CONTRACT_DIGEST` at 7.1.2.
const INPUT_DIGEST: ContractDigest = ContractDigest(2877977940827449716);
/// `<Output as Contracted>::CONTRACT_DIGEST` at 7.1.2.
const OUTPUT_DIGEST: ContractDigest = ContractDigest(-5733840384784845508);

#[test]
fn the_greeting_is_the_one_at_this_version() {
    assert_eq!(<Input as Greeting>::GREETING, GREETING);
}

#[test]
fn the_input_and_output_digests_are_the_ones_at_this_version() {
    assert_eq!(<Input as Contracted>::CONTRACT_DIGEST, INPUT_DIGEST);
    assert_eq!(<Output as Contracted>::CONTRACT_DIGEST, OUTPUT_DIGEST);
}

#[test]
fn the_greeting_is_the_input_digest_composed_with_the_output_digest() {
    assert_eq!(
        <Input as Greeting>::GREETING,
        Handshake::composed(INPUT_DIGEST, &[OUTPUT_DIGEST])
    );
}
