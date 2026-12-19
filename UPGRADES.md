# Upgrades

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
