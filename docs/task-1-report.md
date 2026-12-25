# Task 1 report — deterministic closeout spike

## Implemented

- Added a dependency-free Rust package and `sponsorsafe-spike` binary.
- Added `SpikeConfig`, a deterministic inner-envelope model, operation-order and
  absent-source checks, finite ledger-bound checks, and the fee-bump minimum
  formula `max((n+1)*B, ceil((n+1)*F/n))`.
- Added a SHA-256 implementation and a canonical byte round-trip test for the
  offline envelope.
- Added `SpikeEvidence` validation requiring public hashes, inclusion ledger,
  successful result, actual fee, source absence, and a decrease in
  `numSponsoring`.
- Added an ignored live-proof test that refuses to run without an explicit
  sanitized proof file.
- Added `docs/testnet-proof.md` documenting the still-open gate and the exact
  evidence required to pass it.

## Verification

```text
cargo test --offline
7 passed; 1 ignored (live testnet proof)
cargo metadata --no-deps --format-version 1
one library target and one intended binary target
cargo run --bin sponsorsafe-spike -- --offline
prints a simulated fixture and clearly labels it as non-ledger evidence
```

After Muse's implementation audit, the spike also rejects malformed operation
ordering, explicit operation sources, non-positive/non-decimal USDC amounts,
non-exact sponsorship deltas, and unverified evidence passed to the live
success validator. The offline fixture uses `verification=simulated`.

## Gate status

**BLOCKED / NOT PASSED.** This task does not claim a live Protocol 30 closeout.
No disposable testnet credentials, public transaction hash, Stellar XDR
evidence, or fresh Horizon/RPC reads were available in the workspace. The
offline envelope is explicitly a preflight harness; it is not a replacement for
`stellar-xdr` or a public testnet transaction. Do not move to UI polish or call
the product testnet-proven until that hard gate succeeds through supported tools.

## Follow-up required

1. Add the pinned `stellar-xdr`/StrKey implementation once the toolchain can
   fetch the approved crates.
2. Provision the disposable Protocol 30 fixture using supported CLI/API calls.
3. Produce and independently inspect the public transaction result/meta and
   final account/sponsorship reads.
4. If the exact `Payment? -> ChangeTrust(0) -> AccountMerge` closeout cannot be
   submitted without manual XDR surgery or agent funding, reframe or kill the
   claim as the plan requires.

