# Upgrades

## 7.1.2 to 7.1.3 — the greeting test names no crate version, the format check reads the manifest

Nothing breaks: the schema, the wire frames, the API and the greeting are
unchanged. The greeting of `Input` is still -6797987397193072314, as at 7.1.2.

What changed:

- `tests/greetings.rs` no longer names the crate's own version in its comments
  or its test names. It says the values pinned there, and names what they
  depend on: Signal 18.0.0 (1ba7c85) and Ethos Zero 52.0.1 (ffd49c2). A release
  that does not move the greeting no longer edits the test; the release that
  moves it says so here.
- The flake's `fmt` check runs `cargo fmt --check`, which takes the files and
  the edition from the manifest, in place of rustfmt over a hand-written list
  of files with the edition written a second time.

How to upgrade: nothing to change; a pin moves from the earlier revision to this
one at will.

## 7.1.1 to 7.1.2 — the format check covers the tests, build.rs reruns on its inputs

Nothing breaks: the schema, the wire frames, the API and the greeting are
unchanged. The greeting of `Input` is still -6797987397193072314, as at 7.1.1.

What changed:

- The flake's `fmt` check now runs rustfmt (edition 2021) over `tests/*.rs` as
  well as `src/lib.rs` and `build.rs`.
- `build.rs` prints `cargo:rerun-if-changed` for `signal.ethos` and
  `src/lib.rs`, so it reruns only when its inputs change.
- `tests/greetings.rs` names this version in its comments; its values are
  unchanged.

How to upgrade: nothing to change; a pin moves from the earlier revision to this
one at will.

## 7.1.0 to 7.1.1 — a Nix gate, a build-time check, greeting tests

Nothing breaks: the schema, the wire frames, the API and the greeting are
unchanged. The greeting of `Input` is still -6797987397193072314, as at 7.1.0.

What changed:

- The dead constant `const ETHOS: &str = include_str!("../signal.ethos");` is
  removed from `src/lib.rs`, which is now exactly Ethos Zero 52.0.1's (ffd49c2)
  output for `signal.ethos`.
- `build.rs` generates `signal.ethos` with the ethos-zero library pinned at
  ffd49c2 (a build-dependency) and refuses a build in which the output is not
  byte-identical to `src/lib.rs`, or names a hand-written type.
- `tests/greetings.rs` pins `<Input as signal::Greeting>::GREETING` and the
  `CONTRACT_DIGEST` of `Input` and `Output`, at this version.
- A Nix gate: `flake.nix` on the shared build base, with `Cargo.nix`,
  `crate-hashes.json`, `flake.lock` and `rust-toolchain.toml`.

How to upgrade: nothing to change; a pin moves from the earlier revision to this
one at will.

## 7.0.1 to 7.1.0 — on Signal 18, generated at Ethos Zero 52.0.1

`signal.ethos` is unchanged, so the schema and the wire frames are unchanged.
The greeting moves, because Signal 14 to 18 changed how a digest is made.

What moved:

- signal 13.0.0 (5864ab8) to 18.0.0 (1ba7c85).
- datom-codec 0.40.0 (740e59c) to 0.41.0 (f95ddde), the codec signal 18 takes.
  protos stays at 0.37.0 (e1d7e966).
- `src/lib.rs` is regenerated at Ethos Zero 52.0.1 (ffd49c2). The hand-written
  `impl signal::Contracted for Input` is gone: every generated type now bears
  `::signal::Contracted` with its own `CONTRACT_DIGEST`, and `Input` also bears
  `::signal::Greeting`. The string newtypes `LockName`, `FlowId`, `LockPath` and
  `LockReason` gain `datom_codec::Keying` under `datom`, and derive ordering on
  their archived forms.

What breaks:

- `Input::contract_digest()` and `CONTRACT_SOURCE` no longer exist. The
  greeting is `<Input as signal::Greeting>::GREETING`.
- The greeting of `Input` moves from 59970509058902748 (digest of the source
  text, signal 13) to -6797987397193072314 (`Input`'s own digest composed with
  `Output`'s). A peer on 7.0.1 refuses a peer on 7.1.0; move both together.

How to upgrade: repin signal-orchestrate 7.1.0 together with
meta-signal-orchestrate 8.1.0, signal 18.0.0 and datom-codec f95ddde, so the
graph holds one signal, one datom-codec and one protos. Replace each read of
`contract_digest()` with `<Input as signal::Greeting>::GREETING`, and each
`signal::Contracted` bound that meant the greeting with `signal::Greeting`.
