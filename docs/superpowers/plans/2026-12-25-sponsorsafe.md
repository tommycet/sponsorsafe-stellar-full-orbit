# SponsorSafe Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship one Rust binary that demonstrates a verified Stellar sponsored-account closeout while denying ordinary fee-bumps through its controlled treasury adapter.

**Architecture:** Build the live transaction path first. One Cargo package contains the pure core, classic Stellar XDR/StrKey transaction code, one concrete Horizon/RPC client, durable permit store, pause gate, HTTP API, and an embedded static HTML console. The agent supplies a signed inner XDR; the local sponsor signer signs only the outer fee-bump. There is one localhost listener and no React/Vite runtime in the demo.

**Tech Stack:** Rust stable, SDF `stellar-xdr`/`stellar-strkey` crates pinned after the spike, `serde`, one concrete HTTP/RPC client, Horizon plus Stellar RPC, embedded `assets/index.html`, table-driven Rust tests, golden XDR fixtures, and a small HTTP integration test. Use the existing Stellar CLI or another known-good tool only for disposable testnet provisioning, never as hidden product logic.

**Spec:** `docs/superpowers/specs/2026-12-25-sponsorsafe-design.md`

## Global Constraints

- v1 supports one sponsored classic `G...` agent with one sponsored USDC trustline, exactly zero native XLM, and one approved destination different from agent and sponsor.
- Target Protocol 30 “Bell” testnet. Record the installed Stellar CLI version and ledger protocol version in the README; the official resources page currently lists Stellar CLI 30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0, and Node 22.12 or later.
- The first deliverable is a real testnet `Payment? -> ChangeTrust(0) -> AccountMerge` closeout with agent authorization and sponsor fee-bump; if it fails, revise the product claim before building the console.
- Ordinary requests are denied while paused. One exact, separately acknowledged `CloseoutPermit` may pass once while paused.
- The permit binds passphrase/network, agent, asset/issuer/destination, snapshot/policy/plan hashes, inner XDR, absent operation sources, exact inner fee and inner-fee cap, outer fee bid/cap, unsigned outer payload, sequence, and `PreconditionsV2.ledgerBounds`.
- Read base fee from Horizon fee stats at preview and reservation. For `n` inner operations, inner fee `F`, and current base fee `B`, require outer total fee `bid >= max((n+1)*B, ceil((n+1)*F/n))` and `bid <= cap`; re-read before signing and expire the permit if the minimum rises. Never hard-code a fee amount.
- Agent signatures must satisfy `max(low, medium, high)` for the operations (medium for Payment/ChangeTrust, high for AccountMerge; do not assume thresholds are monotonic); sponsor outer signature must satisfy sponsor low threshold. Require a minimal signer set, reject extra/unused signatures, and reject unsupported envelope fields. Provision the v1 fixture with all thresholds at or above 1.
- Durable permit states use write-ahead persistence, exclusive lock, atomic temp-write/fsync/rename, and byte-identical recovery. Resolve unknown submissions by both inner and outer hashes and label third-party wrapping external.
- Payment amount and sponsorship changes are attributed from included envelope/result/meta; fresh reads verify final account absence and reserve requirement.
- Private keys never enter core functions, public JSON, browser, logs, fixtures, or Git. The agent secret is never held by SponsorSafe; v1 imports agent-signed inner XDR. The sponsor test secret stays in an ignored local file/environment.
- The static console and API are served by one `127.0.0.1` Rust listener.
- `src/bin/spike.rs` is a temporary Task 1 harness only; after the live gate, move reusable code into `src/tx.rs` and `src/main.rs`, then delete the spike binary so the final package exposes one binary.
- The repository must provide one secret-free offline demo command for judges; disposable live-testnet provisioning may read ignored local secrets but must publish sanitized transaction hashes and exact run steps.
- Cut React/Vite, generic traits, fleet support, hosted SaaS, live revoke execution, broad entry support, authenticated approvals, mutation/fuzz/property dependencies, and Playwright from the hackathon v1.

---

## File Structure

```text
.gitignore
Cargo.toml
Cargo.lock
rust-toolchain.toml
src/
  main.rs                  # CLI dispatch and one HTTP listener
  core.rs                  # pure models, blockers, reserve math, planner, consistency checks
  tx.rs                    # XDR decode/build/signature/fee/operation validation
  rpc.rs                   # concrete Horizon + Stellar RPC calls and response mapping
  store.rs                 # locked durable permit/consistency state
  gate.rs                  # pause linearization and one-shot permit admission
  http.rs                  # JSON endpoints and embedded asset serving
assets/
  index.html               # static incident console; no business rules
fixtures/
  canonical-sponsored-usdc.json
  unsupported-extra-entry.json
tests/
  core_cases.rs
  tx_golden.rs
  gate_store.rs
  http_flow.rs
  testnet_closeout.rs      # ignored by default; explicit testnet flag
scripts/
  provision-testnet.ps1
  demo-testnet.ps1
docs/
  demo-script.md
  testnet-proof.md
README.md
```

`.gitignore` must contain `target/`, `.env`, `*.secret`, `testnet-secrets/`, and `permit-store/` before any key or signed envelope is generated. Commit source frequently once the repository is initialized.

## Task 1: Testnet transaction spike — hard go/no-go gate

**Files:**
- Create: `.gitignore`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/bin/spike.rs`, `src/tx.rs`
- Test: `tests/testnet_closeout.rs`
- Evidence: `docs/testnet-proof.md`

**Interfaces:**
- `SpikeConfig { network_passphrase, sponsor_public, agent_public, destination, usdc_issuer, max_fee_stroops }` reads public IDs from arguments and secrets only from ignored local configuration.
- `SpikeEvidence { inner_hash, outer_hash, inclusion_ledger, result_code, payment_amount, actual_fee, source_absent, sponsor_before, sponsor_after }` contains no secrets.

- [ ] **Step 1: Create the ignore file and write the failing evidence test** asserting that a successful closeout must include transaction result/meta, exact payment amount, source-account absence, and sponsor accounting before/after.
- [ ] **Step 2: Run `cargo test --test testnet_closeout`; confirm it fails because the spike has no evidence type or transaction builder.**
- [ ] **Step 3: Pin the XDR/StrKey crates and build a transaction round-trip** with `PreconditionsV2.ledgerBounds`, canonical network hash, operation sources, and signatures. Confirm decoding returns the same bytes/hash.
- [ ] **Step 4: Provision a disposable Protocol 30 testnet fixture through a documented script.** Create the sponsored agent account, one USDC trustline, nonzero USDC balance, and an authorized destination trustline. Record the CLI/protocol versions, exact provisioning commands, public IDs, and no-secret prerequisites in `docs/testnet-proof.md`; do not rely on manual XDR surgery.
- [ ] **Step 5: Build an inner transaction with `Payment` (only when USDC is nonzero), `ChangeTrust(0)`, and `AccountMerge` to the single destination. Set sequence to agent sequence + 1, leave every operation source absent, set finite ledger bounds, and derive inner fee from current base fee × operation count.**
- [ ] **Step 6: Import the agent-signed inner XDR, verify a minimal signer set meets `max(low, medium, high)` and no extra signatures, build an outer fee-bump with `bid >= max((n+1)*B, ceil((n+1)*F/n))` and below the cap, then sign only the outer envelope with the sponsor.**
- [ ] **Step 7: Submit and fetch by inner hash.** Inspect the included outer envelope to confirm the sponsor is the fee source, then fetch result/meta. Record exact operation successes, destination payment amount, actual fee, inclusion ledger, source absence, and sponsor `numSponsoring`/minimum-balance change.
- [ ] **Step 8: Make the gate decision.** If the atomic closeout is not included with expected final state by 2026-12-26 01:00 UTC, stop and revise the product claim. Do not build UI polish around an unproven path.
- [ ] **Step 9: Remove the temporary spike binary after a pass.** Move reusable transaction code into `src/tx.rs` and `src/main.rs`, delete `src/bin/spike.rs`, and assert `cargo metadata --no-deps` exposes only the intended binary target.

**Pass gate:** one real closeout hash, one included result/meta, agent account absent, destination payment attributable to the transaction, sponsor accounting changed as predicted, and no secret in evidence.

## Task 2: Implement the pure core and snapshot blockers

**Files:**
- Create: `src/core.rs`, `fixtures/canonical-sponsored-usdc.json`, `fixtures/unsupported-extra-entry.json`
- Test: `tests/core_cases.rs`

**Interfaces:**
- `AccountSnapshot { account_id, balance_stroops, sequence, flags, thresholds, signers, num_sub_entries, num_sponsoring, num_sponsored, entries, ledger_sequence, complete }`.
- `NetworkContext { network_id, passphrase_hash, current_ledger, base_fee_stroops, base_reserve_stroops }`.
- `validate_snapshot(snapshot, network) -> Result<ValidatedSnapshot, Vec<Blocker>>`.
- `inspect(snapshot) -> ExposureReport` and `plan_closeout(snapshot, request) -> Result<CloseoutPlan, Vec<Blocker>>`.

- [ ] **Step 1: Write table-driven failing cases** for canonical state, zero USDC, extra trustline/offer/data/signer, pool-share trustline, claimable balance, `numSponsoring > 0`, liabilities, unauthorized/frozen trustline, wrong issuer/network, stale sequence, incomplete pagination, and inconsistent `numSubEntries`/`numSponsored`.
- [ ] **Step 2: Run `cargo test --test core_cases`; confirm the blocker codes are not implemented.**
- [ ] **Step 3: Implement exact integer reserve math** from supplied base reserve and enumerated sponsored entries. Use domain-separated canonical hashes of raw XDR/entry bytes, not ad-hoc map-order JSON hashes.
- [ ] **Step 4: Implement the narrow planner.** Require the canonical fixture invariant `numSponsoring=0`, `subentry_count=1`, exactly one ordinary USDC trustline, no offers/data/extra signers/pool-share trustline/claimable balance naming the agent, and `numSponsored=3` with sponsor fields equal to the sponsor. Require exactly zero native XLM at planning, destination distinct from agent/sponsor with authorized issuer trustline and `limit - balance - buyingLiabilities >= amount`, no liabilities, and no unsupported entries. Emit `Payment -> ChangeTrust(0) -> AccountMerge` or `ChangeTrust(0) -> AccountMerge` for zero balance.
- [ ] **Step 5: Run the table suite and assert every unsupported shape returns a stable blocker and no executable plan.**

**Pass gate:** deterministic canonical plan and reserve report; all listed unsupported states fail closed.

## Task 3: Implement XDR validation, signatures, and fee rules

**Files:**
- Modify: `src/tx.rs`
- Test: `tests/tx_golden.rs`

**Interfaces:**
- `decode_inner(xdr) -> Result<InnerEnvelope, TxError>`.
- `validate_inner(inner, plan, network) -> Result<ValidatedInner, Vec<Blocker>>`.
- `build_fee_bump(inner, sponsor, fee_bid, bounds) -> Result<UnsignedOuter, TxError>`.
- `validate_outer(outer, binding, network) -> Result<ValidatedOuter, Vec<Blocker>>`.

- [ ] **Step 1: Add golden fixtures** for nonzero three-operation and zero two-operation inner envelopes plus their fee-bump envelopes. Assert exact hashes and operation order.
- [ ] **Step 2: Implement source and field validation:** non-muxed agent transaction source, every operation source absent, exact issuer/asset/amount/destination, sequence exactly current + 1, no muxed accounts, memo, Soroban data/extensions, extra signers, min-sequence, sequence-age/gap, or time-bound preconditions.
- [ ] **Step 3: Implement threshold validation:** Payment/ChangeTrust medium and AccountMerge high; require a minimal agent signer set with weight ≥ `max(low, medium, high)`, reject duplicate/unused/non-Ed25519/pre-auth/hash-X signatures, and require sponsor low-threshold authorization on the outer envelope.
- [ ] **Step 4: Implement fee validation:** with inner operation count `n`, current base fee `B`, inner fee `F`, and acknowledged `max_inner_fee`, require `F <= max_inner_fee`, outer bid `>= max((n+1)*B, ceil((n+1)*F/n))`, and `bid <= acknowledged cap`; check sponsor available XLM after minimum reserve and selling liabilities. Reject cap/bid below minimum or inner fee above its cap.
- [ ] **Step 5: Implement `PreconditionsV2.ledgerBounds` with nonzero max ledger and validate inclusion `minLedger <= L < maxLedger`; before submission require `currentLedger < maxLedger - 1` so the next ledger cannot already be outside the bound. Reject all unbound precondition fields.**
- [ ] **Step 6: Mutate one field at a time in golden tests:** network, source, destination, amount, issuer, sequence, bounds, memo, muxed address, operation source, signature, inner fee, inner-fee cap, outer fee bid, and outer cap. Assert a typed failure for every mutation.

**Pass gate:** all golden and mutation-table tests pass; no transaction can be admitted with an altered field or impossible fee.

## Task 4: Add the concrete Horizon/RPC adapter

**Files:**
- Create: `src/rpc.rs`
- Test: `tests/http_flow.rs` with a fake HTTP transport

**Interfaces:**
- `read_account_horizon(account) -> Result<AccountSnapshot, RpcError>` enumerates account subentries and sponsorship links.
- `read_raw_entries_rpc(keys, ledger) -> Result<Vec<RawEntry>, RpcError>` fetches known raw ledger entries.
- `read_latest_ledger_horizon() -> Result<LedgerContext, RpcError>` includes Horizon fee stats and base reserve; RPC latest ledger is used only for raw-entry reads and final inclusion state.
- `submit_fee_bump(xdr) -> Result<SubmitResponse, RpcError>` and `get_transaction_by_inner_hash(hash) -> Result<TransactionRecord, RpcError>`.

- [ ] **Step 1: Write fake HTTP tests** for Horizon/RPC ledger mismatch, pagination omission, `NOT_FOUND`, success, failed transaction, and rate/error mapping.
- [ ] **Step 2: Implement one concrete client** for Horizon enumeration, fee stats/base reserve, RPC raw entry reads, submit, and transaction lookup. Do not create a general provider plugin interface.
- [ ] **Step 3: Cross-check completeness:** require Horizon `subentry_count`, `num_sponsoring`, `num_sponsored`, paginated trustlines/offers/data/signers/claimable-balance queries, and known RPC raw entries to agree; fail closed because RPC `getLedgerEntries` cannot enumerate an account by itself. Read Horizon → RPC → Horizon and reject relevant ledger/sequence/balance drift.
- [ ] **Step 4: Implement lookup semantics:** `NOT_FOUND` is `Unknown`, never `Failed` or `Expired`; when an inner hash is included, inspect the actual outer envelope fee source and fee. Expire only after `latestLedger >= maxLedger`, the retention window still covers the submission, and the inner hash remains absent; otherwise return `NeedsReview`.
- [ ] **Step 5: Run fake transport tests and replay the Task 1 evidence through the adapter.**

**Pass gate:** the adapter cannot produce a `verified` result from stale, partial, mismatched, or merely `NOT_FOUND` state.

## Task 5: Implement durable permit store and pause gate

**Files:**
- Create: `src/store.rs`, `src/gate.rs`
- Test: `tests/gate_store.rs`

**Interfaces:**
- `PermitState = prepared | reserved | signed | dispatching_unknown | included_own | included_external | included_failed | validation_failed | voided_local_only | expired`; represent `needs_review` as a recovery/verification outcome rather than a terminal permit state.
- `reserve_permit(binding, signed_inner) -> Result<PermitId, StoreError>`.
- `admit_submission(request, current_state) -> SubmissionDecision`.
- `recover_permit(id) -> Result<RecoveryAction, StoreError>`.

- [ ] **Step 1: Write failing state-machine tests** for ordinary request denied while paused, exact permit admitted once, altered/replayed permit denied, request reserved before pause treated as in-flight, a local void that does not revoke the agent-signed inner XDR, zero-threshold rejection, and one-live-per-agent/sequence enforcement.
- [ ] **Step 2: Implement exclusive file locking and temp-write → flush/fsync → rename → directory-fsync.** Store binding, signed inner XDR, unsigned outer payload, actual signed outer bytes after sponsor signing, and state in an ignored permit directory with mode `0600`; persist `dispatching_unknown` and the exact signed outer bytes before any network call; enforce one live permit per network/agent/sequence; never log, export, or return the signed outer envelope.
- [ ] **Step 3: Add crash tests** after `Reserved`, after sponsor signing, after dispatch, and after inclusion before terminal persistence. Recovery may only re-submit byte-identical signed bytes or re-sign identical unsigned bytes whose resulting outer hash matches the reserved hash.
- [ ] **Step 4: Resolve unknown by inner hash first, then inspect outer envelope.** Mark `included_own` only when the included outer envelope is byte/hash-identical to SponsorSafe’s reserved signed envelope; mark `included_external` when another wrapper or fee differs; a local void only changes this adapter’s record and cannot revoke the agent-signed inner XDR; keep `NOT_FOUND` unknown until `maxLedger` and the RPC/Horizon retention window are satisfied.
- [ ] **Step 5: Run the full gate/store matrix, including second-process lock refusal, corrupt/truncated store, duplicate submit, `DUPLICATE`, and `TRY_AGAIN_LATER`.**

**Pass gate:** a crash cannot burn or mutate a permit; ordinary paused requests remain denied and only the exact closeout can pass once.

## Task 6: Implement consistency-bundle verification

**Files:**
- Modify: `src/core.rs`, `src/rpc.rs`
- Test: `tests/core_cases.rs`, `tests/http_flow.rs`

**Interfaces:**
- `ConsistencyBundle { binding, pre_entries, inner_envelope_xdr, outer_envelope_xdr, result_xdr, meta_xdr, inclusion_ledger, final_entries, verification }`.
- `verify_bundle(bundle, fetched_record, final_state) -> VerificationResult`.

- [ ] **Step 1: Write failing proof tests** that mutate Payment amount, result code, fee source, actual fee, sponsor counter metadata, final account state, network, ledger bounds, and any stored XDR.
- [ ] **Step 2: Implement payment attribution from the included envelope operation plus successful result/meta destination-trustline delta, not a raw balance difference.** Call the output a provider-attested consistency bundle, not a trustless proof.
- [ ] **Step 3: Implement sponsor accounting verification from transaction metadata at inclusion and fresh final reads at/after inclusion.** State that Horizon/RPC reads are a consistency check, not an atomic snapshot; the transaction’s all-or-nothing execution is the safety boundary.
- [ ] **Step 4: Mark fixture and dry-run bundles `simulated`; mark `verified` only after inclusion, matching public chain evidence, source absence, and expected sponsor requirement.**
- [ ] **Step 5: Run tamper and mismatch tests; call the artifact a “consistency bundle,” not an independent attestation.**

**Pass gate:** no altered public evidence can produce `verified`; no fixture can display as live.

## Task 7: Serve the embedded console and minimal commands

**Files:**
- Create: `src/http.rs`, `assets/index.html`, `README.md`
- Modify: `src/main.rs`
- Test: `tests/http_flow.rs`

**Interfaces:**
- Commands: `sponsorsafe serve`, `sponsorsafe demo-fixture`, `sponsorsafe proof-verify <bundle>`.
- Routes: `GET /`, `GET /api/health`, `GET /api/incident`, `POST /api/pause`, `POST /api/closeout/preview`, `POST /api/closeout/submit`, `POST /api/proof/verify`.

- [ ] **Step 1: Write HTTP contract tests** for fixture incident, pause denial, one-shot permit admission, proof mismatch, and redacted responses.
- [ ] **Step 2: Embed `assets/index.html` at compile time and serve it plus JSON routes from one `127.0.0.1` listener.** Do not start Vite, a second dev server, or an automatic browser process.
- [ ] **Step 3: Render only server JSON:** exposure, ordinary pause boundary, one-shot closeout exception, blockers, agent signature status, fee bid/cap, ledger bounds, and consistency result. Use plain accessible HTML/CSS/vanilla JS.
- [ ] **Step 4: Add fixture labels and exact wording:** “ordinary requests denied through this adapter,” “one closeout permit,” “agent signature required,” “third-party fee sources outside scope,” and “local acknowledgment, unauthenticated.”
- [ ] **Step 5: Run HTTP tests with networking disabled and assert the process opens exactly one configured port.**

**Pass gate:** a cold judge can run one command, open one URL, and complete the fixture story without external services.

## Task 8: Rehearse, verify, and package the submission

**Files:**
- Create: `scripts/provision-testnet.ps1`, `scripts/demo-testnet.ps1`, `docs/demo-script.md`, `docs/testnet-proof.md`
- Modify: `README.md`
- Test: `tests/testnet_closeout.rs` (ignored unless `SPONSORSAFE_TESTNET=1`)

- [ ] **Step 1: Provision a fresh disposable fixture** and record sponsor/agent/destination/issuer IDs, base fee/reserve, thresholds, `numSubEntries`, `numSponsored`, liabilities, and ledger sequence.
- [ ] **Step 2: Record the earlier ordinary fee-bumped USDC payment hash** for the deterministic demo before pausing.
- [ ] **Step 3: Pause ordinary requests and record a local `DenyPaused` decision.** Keep the caveat that other fee sources and in-flight envelopes are outside scope.
- [ ] **Step 4: Show `LowReserve` revoke preflight as `simulated` unless a disposable live failure is captured and linked.**
- [ ] **Step 5: Create and reserve the one exact closeout permit, submit while paused, poll by inner hash, and verify SponsorSafe’s outer fee source won inclusion.**
- [ ] **Step 6: Verify result/meta and fresh final reads:** all operations succeeded, payment amount matches the bound snapshot, actual fee is within cap, agent/trustline are absent, destination USDC and any actual native-balance merge delta are attributed from result/meta, and sponsor accounting changed by expected units × observed base reserve.
- [ ] **Step 7: Run negative testnet cases for wrong signature, altered destination, changed balance/sequence, expired bounds, nonzero liabilities, and extra subentry.** Each must block or fail atomically with no false `verified` bundle.
- [ ] **Step 8: Run `cargo test`, the one-command secret-free offline fixture flow, and one fresh live rehearsal.** Put public hashes and sanitized evidence above the fold in README; label every fixture/live/simulated state and make the live script’s local-secret requirement explicit.
- [ ] **Step 9: Freeze features, record the 60-second demo, and submit by 2026-12-29 19:30 UTC for the 20:00 UTC deadline.**

## Delivery Gates

Current planning time: **2026-12-25 18:12 UTC**. The submission deadline is **2026-12-29 20:00 UTC**, about 73 hours 48 minutes away.

| Gate | Target | Artifact |
|---|---|---|
| Hard protocol spike | 2026-12-26 01:00 UTC | Real closeout hash, result/meta, final reads, and sponsor accounting delta |
| Core and transaction validation | 2026-12-27 12:00 UTC | Blockers, golden XDR, fee/threshold/bounds validation, adapter replay |
| Durable gate/proof | 2026-12-28 06:00 UTC | Crash/restart state tests, one-shot pause exception, consistency verifier |
| Embedded console | 2026-12-28 18:00 UTC | One-port fixture flow with exact wording |
| Rehearsal/code freeze | 2026-12-29 07:15 UTC | Fresh hashes, README, recorded demo |
| Submission | 2026-12-29 19:30 UTC | Public repo, verifiable references, form submitted |

## Scope cuts

Do not build React, Vite runtime, generic provider/signer plugins, fleet analytics, generic account recovery, live sponsorship revoke execution, Soroban closeout, smart-account/ML-DSA features, authenticated enterprise approvals, hosted SaaS, KMS/HSM, broad fuzz/property/mutation suites, or a large dashboard. The first eight hours belong to the testnet spike; if it fails, revise the claim instead of adding abstractions.

Muse reviews place the credible build range at **64–68 conditional**; the latest implementation audit scores the current fixture-only branch at **35/100** and raises it only after the live closeout and thin pause/permit demo pass. These are execution targets, not an achieved score or a win guarantee. The strongest failure mode is spending the first day on XDR/signing and fixture provisioning without demonstrating the cooperative closeout.

## Self-review

- **Spec coverage:** Task 1 demonstrates the real closeout. Tasks 2–3 cover state, reserve, XDR, fees, thresholds, and bounds. Task 4 maps real ledger APIs. Task 5 handles pause/permit durability. Task 6 verifies consistency evidence. Task 7 serves the single-port UI. Task 8 packages live evidence and the demo.
- **Placeholder scan:** No unresolved placeholder markers or vague “handle edge cases” steps remain. Every task names files, interfaces, commands or assertions, and a pass gate.
- **Type consistency:** `CloseoutRequest`, `ApprovalBinding`, `CloseoutPermit`, `ConsistencyBundle`, and the gate states use the same fields and state names across tasks.

**Execution handoff:** Plan complete and saved to `docs/superpowers/plans/2026-12-25-sponsorsafe.md`. Use subagent-driven development for each task with review between tasks, or use executing-plans for inline checkpoints.
