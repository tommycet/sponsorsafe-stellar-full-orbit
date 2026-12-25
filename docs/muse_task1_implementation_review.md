# Muse Task 1 implementation review\n\nThis review was generated against commit d70e7ee before the follow-up validation fixes in dae7ca9. It is retained as an adversarial audit record; the current branch is the source of truth.\n\n## Verdict: conditional GO for the live spike only; NO-GO for UI or product claims

I audited commit `d70e7ee` statically. I did **not** run Cargo: the downloaded repository failed an execution-risk check, so compilation and test passage remain unverified.

### Facts

- The spike is dependency-free, secret-free, and `--live` deliberately exits without submitting. [tx.rs](https://l.meta.ai/?u=https%3A%2F%2Fgithub.com%2Ftommycet%2Fsponsorsafe-stellar-full-orbit%2Fblob%2Fsponsorsafe%2Ftask1-spike%2Fsrc%2Ftx.rs&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)
- `docs/testnet-proof.md` honestly says **“not yet passed”** and labels hashes/ledger as fixtures. [testnet-proof.md](https://l.meta.ai/?u=https%3A%2F%2Fgithub.com%2Ftommycet%2Fsponsorsafe-stellar-full-orbit%2Fblob%2Fsponsorsafe%2Ftask1-spike%2Fdocs%2Ftestnet-proof.md&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)
- There is no Stellar XDR, signing, RPC/Horizon access, treasury adapter, pause mechanism, or public chain evidence in the audited slice.

### Blocking flaws

1. **Absent-source check is bypassable.** `canonical_bytes` rejects entries in the redundant `operation_sources` vector, but still encodes `Operation.source` when present. Decoding then manufactures `operation_sources = [None, …]`, creating inconsistent representations. Only separately calling `validate_shape` catches both. Officially, an omitted operation source means the transaction source. [Operations](https://l.meta.ai/?u=https%3A%2F%2Fdevelopers.stellar.org%2Fdocs%2Flearn%2Ffundamentals%2Ftransactions%2Flist-of-operations&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)
2. **Operation order is not enforced.** `validate_shape` requires only ≤3 individually permitted operations and a final merge. It accepts merge-only, payment→merge, change-trust→payment→merge, duplicate payments, duplicate trust deletions, and even merge→merge. It therefore does not prove `Payment? → ChangeTrust(0) → AccountMerge`. This matters because merge requires no non-signer subentries and fails if the agent sponsors anything.
3. **Amounts and identities are strings, not Stellar values.** Any nonempty payment amount passes, including zero, negative, exponent, or excess-precision forms; there is no stroop `i64`, exact-balance, or omit-zero-payment rule. Account strings receive no StrKey/checksum/muxed-account validation—tests use `GAGENT` and similar. Sponsor may equal destination despite the error claiming all three are distinct; issuer may collide with agent/destination. Network passphrase is not pinned to testnet.
4. **Fee/sequence validation is incomplete.** Inner fee and sequence are unchecked; `max_fee_stroops` is never applied. The outer-fee formula itself is the correct validity floor: maximum of `(n+1)×baseFee` and `ceil((n+1)×innerFee/n)`. Stellar requires both the `n+1` minimum and outer per-operation fee at least the inner per-operation fee. [Fee bumps](https://l.meta.ai/?u=https%3A%2F%2Fdevelopers.stellar.org%2Fdocs%2Fbuild%2Fguides%2Ftransactions%2Ffee-bump-transactions&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A) But this is not a surge/inclusion bid, replacement-by-fee calculation, sponsor-balance check, or cap enforcement.
5. **Custom bytes are deterministic, not canonical Stellar bytes.** Length-prefixed strings make the encoding mostly unambiguous, but semantically equal amounts such as different decimal spellings hash differently. It omits memo, extra signers, other preconditions, signatures, thresholds, and real account/asset XDR. Its hash must never be called an inner-transaction hash. Stellar transactions use XDR, and signatures commit to the network passphrase. [Transactions](https://l.meta.ai/?u=https%3A%2F%2Fdevelopers.stellar.org%2Fdocs%2Flearn%2Ffundamentals%2Ftransactions%2Foperations-and-transactions&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)
6. **SHA-256 looks standard but is under-tested.** Constants, padding, and compression appear correct; only the empty-string vector is tested. No boundary or multi-block vectors. Hand-rolling it adds risk without product value.
7. **Evidence validator validates assertions, not evidence.** Any nonempty hash strings, positive fee/ledger, `tx_success`, `source_absent=true`, and *any* `numSponsoring` decrease pass. It does not require decrease by exactly three, valid 64-hex hashes, accounts, network, envelope, result/meta XDR, operation results, destination deltas, or sponsor XLM reconciliation. The ignored live test merely searches for three substrings in a local JSON file and can be forged trivially. [tests](https://l.meta.ai/?u=https%3A%2F%2Fgithub.com%2Ftommycet%2Fsponsorsafe-stellar-full-orbit%2Fblob%2Fsponsorsafe%2Ftask1-spike%2Ftests%2Ftestnet_closeout.rs&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)
8. **Misleading labels remain.** “Closeout verifier,” `canonical_bytes`, `inner_hash`, and test name `success_evidence_requires_result_meta_and_accounting` overstate reality; there is no result-meta field. The printed fixture JSON also lacks a `simulated` marker, so detached JSON looks like live proof despite the preceding disclaimer.

Minor issues: incomplete JSON control-character escaping, unpinned “stable” Rust toolchain, possible cursor addition overflow on 32-bit targets, and panics via `expect` in the fixture binary.

### Assumptions and missing evidence

Assumed, not proven: sponsor carries exactly two reserves for the sponsored account plus one for its USDC trustline; agent has no other subentries, liabilities, sponsorships, `AUTH_IMMUTABLE`, or threshold problem; destination has an authorized USDC trustline with headroom. Sponsored-entry removal should reduce sponsor `numSponsoring`, but the exact three-entry delta needs chain proof. [Sponsored reserves](https://l.meta.ai/?u=https%3A%2F%2Fdevelopers.stellar.org%2Fdocs%2Fbuild%2Fguides%2Ftransactions%2Fsponsored-reserves&h=AUBTARJmdts5uKW7fEyduklnn9pxoJ2gWBHvgPSUK9ppdPCvw-RE44yJZgmxyJa5MOry9AQghTWcKUh9P0_6-f-8rNDLtic5gmEdz_59p3hi9cnCwId8QdnLWNwGgI9ZWK9M4A)

Also remember the boundary: anyone possessing the signed inner transaction can fee-bump it; SponsorSafe controls only its treasury path.

### Smallest next step preserving the hard gate

Stop expanding the offline model. Using a supported Stellar SDK/CLI—not hand-built XDR—run one disposable testnet fixture: sponsored agent plus sponsored USDC trustline, exact USDC balance, agent-signed inner transaction with absent operation sources, sponsor-signed outer fee bump, submission, and independent fetch by inner hash. No UI before this passes.

Mandatory public evidence: setup and closeout hashes; network; sponsor/agent/destination/issuer addresses; before/after account entries at named ledgers; decoded inner/outer envelopes showing operations, sources, sequence, bounds, fees, and signers; result and meta XDR; exact payment stroops and destination USDC delta; actual fee and sponsor XLM delta; agent/trustline deletion; and sponsor `numSponsoring` falling by exactly three, preferably reconciled from meta rather than racy account reads.

### Score

- **As pushed: 35/100** for Full Orbit.
- **If live gate passes and a thin treasury-pause/closeout demo follows: 64–68/100.**
- **Fixture-only submission: below 45/100; NO-GO for the claimed product.**

**Decision: GO only on the live testnet spike now. If exact closeout evidence is not produced by the hard gate, stop UI work and narrow or pivot.**
