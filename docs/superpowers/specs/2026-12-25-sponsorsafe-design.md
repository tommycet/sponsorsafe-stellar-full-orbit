# SponsorSafe design specification

Date: 2026-12-25  
Status: final concept and protocol scope; the atomic closeout path remains a testnet acceptance gate.

## Decision

Build **SponsorSafe**, an open-source Stellar operator tool for **cooperative decommissioning of a sponsored classic account**. Its narrow v1 handles one sponsored zero-XLM agent account with one sponsored USDC trustline. It gates new fee-bumps submitted through the operator's own treasury adapter, compiles an agent-authorized closeout transaction, and verifies fresh ledger state after execution.

> **SponsorSafe pauses ordinary agent fee-bumps at its treasury-controlled adapter, then permits one exact, separately acknowledged closeout when the agent's required signers cooperate.**

This is a closeout tool, not a global kill switch or hostile-agent containment product. Pause denies ordinary new inner transactions through the controlled adapter. While paused, the adapter may admit exactly one separately acknowledged closeout whose complete agent-signed inner XDR and sponsor-signed outer fee-bump match the permit. It writes a durable `reserved` record with the exact payload before sponsor signing. After a crash, it can recover only that byte-identical envelope; no changed fee, operation, destination, sequence, or ledger bound is accepted. A submit timeout is resolved by checking both bound inner and submitted outer hashes and inspecting the included envelope. If another fee source wrapped the same inner transaction, label the inclusion external; do not claim SponsorSafe paid or executed it. SponsorSafe cannot recall an in-flight fee-bump, prevent another fee source from wrapping a valid signed inner transaction, or sweep assets and merge an account without signatures meeting the agent's required threshold. If those signatures are unavailable, the truthful state is **“ordinary treasury submissions are paused; closeout blocked by missing agent authorization.”**

## Why this is the selected hackathon idea

Full Orbit scores working product (30), innovation (25), market fit (25), and code quality (20). The organizers emphasize a sharp working project and verifiable claims. Agent wallets, generic spending limits, reserve dashboards, and payment middleware are crowded directions in the public scan. Stellar already documents the basic zero-XLM agent and fee-bump pattern, so the novelty is not “a pause button” or generic reserve math.

The defensible wedge is the authority-aware lifecycle from live sponsorship state to an ordered, agent-authorized atomic closeout and a consistency bundle for the resulting reserve requirement. SignerReach Reserve is adjacent reserve/fee preflight for signer changes; its published scope excludes trustline and sponsorship closeout. ReserveOps is adjacent read-only sponsored-reserve inventory. Neither comparison proves a private Full Orbit build is absent. The hackathon build list is private, so direct event duplication remains unknown.

The market is not validated. Initial users are Stellar wallet, treasury, or agent-platform operators who provision classic sponsored accounts and need controlled offboarding. No operator interviews, production counts, or paid-pilot commitments are established yet. Treat the startup path as a hypothesis to test after the demo, not as evidence for the hackathon score.

## User and demo scenario

Maya operates a treasury adapter that fee-bumps transactions for a classic Stellar agent account. The agent has exactly 0 XLM, one sponsored USDC trustline, and a nonzero USDC balance. Maya needs to retire the account after a job ends. One approved destination, different from both agent and sponsor, already has the exact USDC issuer trustline and available limit; it receives the USDC payment and is the account-merge destination. The agent still has enough signer weight to meet the maximum threshold required by the closeout operations.

SponsorSafe displays the current ledger and the sponsor's recorded reserve exposure. A direct sponsor-only revoke dry-run explains why the zero-XLM account cannot assume the reserve. Maya pauses new requests through her treasury adapter. She then reviews the exact asset amount and single destination, acknowledges the plan locally, and imports an agent-signed inner transaction whose signer weight meets the maximum threshold required by Payment, ChangeTrust, and AccountMerge. The agent supplies its signed XDR; SponsorSafe never signs as the agent. The sponsor separately signs and pays the outer fee-bump. SponsorSafe submits one fee-bumped inner transaction with these operations, in order:

1. `Payment` of the USDC balance recorded in the bound snapshot to the approved destination (only if the balance is nonzero; any balance or sequence drift observed before signing invalidates the permit).
2. `ChangeTrust` with limit zero for the now-empty agent trustline.
3. `AccountMerge` from the agent to the approved destination. The snapshot starts at zero XLM; incoming XLM observed before signing invalidates the permit, while XLM arriving after the final re-read is transferred by the merge and recorded in the consistency bundle.

All operations are in the same inner transaction, so a failure does not commit a partial sweep or trustline deletion. The fee-bump pays network fees; it does not fund the USDC payment or satisfy reserve requirements. Acknowledgment binds the exact inner XDR, ledger bounds, sponsor fee bid and cap, and canonical unsigned outer-envelope payload. SponsorSafe attributes the USDC amount to this transaction's included operation result/metadata, then uses fresh reads to verify source-account absence and sponsor reserve accounting. It reports reduced reserve requirement/capacity; it does not say XLM was transferred back to the sponsor or infer attribution from a simple before/after balance difference.

This sequence is the canonical v1 candidate, not a guarantee derived from docs alone. It must pass the live testnet acceptance flow before the README or demo describes it as proven. The account may be sponsored and still be mergeable; an account that sponsors others cannot merge. Non-signer subentries and nonzero trustline balance/liabilities must be cleared. Signer removal during merge does not remove the requirement to meet the merge operation's authorization threshold.

## Authority and safety boundary

| State | SponsorSafe may do | SponsorSafe must not claim |
|---|---|---|
| Cooperative agent; required signature present | Gate its own adapter, prepare exact XDR, request a local operator acknowledgment, submit, and verify closeout | That another fee source is blocked |
| Missing or refusing agent signer | Deny new submissions through its own adapter and report blockers | That it can sweep, remove the trustline, merge, or release sponsorship |
| Suspected compromised agent | Deny new submissions through its own adapter; identify that other fee sources remain possible | Global freeze, account recovery, or reserve recovery |
| Stale or unsupported account state | Show `NeedsReview`; export evidence | A safe executable plan |

Pause semantics are explicit: after pause acknowledgment, ordinary agent requests are denied. A separate one-shot `CloseoutPermit` is the only exception. It embeds the complete `ApprovalBinding`, agent-signed inner XDR, sponsor fee source, exact inner-fee cap and outer fee bid/cap, unsigned outer payload, sequence, snapshot/policy hashes, and ledger bounds. The adapter durably writes `reserved` before sponsor signing, persists the exact signed outer bytes and `dispatching_unknown` before any network call, then records terminal `included_own`, `included_external`, `included_failed`, `validation_failed`, `voided_local_only`, or `expired` states. `needs_review` is a nonterminal outcome, not a claim of expiry. A local void does not revoke an agent-signed inner transaction; another fee source may still submit it until expiry or sequence consumption. It may persist the exact signed outer XDR privately with mode `0600` for recovery, but never returns, logs, or exports it; after a crash only byte-identical resubmission is allowed. Resolve an unknown submit by checking both inner and outer hashes and inspecting the included envelope/fee source. If a third-party wrapper wins, report it as external. `NOT_FOUND` remains unknown until `latestLedger >= maxLedger` and the retention window still covers the search; otherwise return `NeedsReview`. The v1 store uses one process plus an exclusive file lock, one live permit per agent/sequence, and atomic write/fsync. Requests already submitted, any envelope signed before pause, and a valid inner transaction wrapped by a third party remain outside this guarantee. The UI must state both the ordinary-request denial and this closeout exception next to the pause control.

## v1 scope

### Must demo

- A Protocol 30 “Bell” testnet fixture with the installed CLI/protocol versions recorded; no smart-account or ML-DSA feature is required for v1.
- One testnet sponsor, one classic `G...` agent, one sponsored USDC trustline, one pre-approved destination with the exact issuer trustline, and one treasury fee-bump adapter.
- A fresh, itemized snapshot with ledger sequence, balances, account flags/thresholds/signers, trustline state, sponsorship counts, and network base reserve.
- One successful treasury fee-bumped USDC payment before pause, labeling the inner USDC transfer separately from the outer XLM fee.
- A typed revoke dry-run that reports `LowReserve` for the zero-XLM fixture based on the verified reserve preconditions. Label it `simulated` unless a disposable live testnet result is captured; do not present fixture output as a live rejection.
- A pause acknowledgment followed by an ordinary adapter request denied as `DenyPaused`.
- One exact, separately acknowledged `CloseoutPermit` that allows the matching closeout while paused; ordinary, altered, expired, or replayed requests remain denied.
- A dry-run closeout with exact destination, amount, operation order, network, sequence, finite ledger bounds, fee bid/cap, snapshot hash, and expected postconditions.
- One explicit local operator acknowledgment and an agent signature meeting the required threshold. Label the acknowledgment as local, not authenticated.
- One real testnet closeout, with transaction hash and a fresh independent post-state read.
- A machine-readable consistency bundle and an offline verifier that detects mismatched public chain evidence; do not call it an independent attestation.

### Explicitly unsupported in v1

Fail closed if the account has extra trustlines, offers, data entries, claimable balances, liquidity-pool shares, unexpected signers or signer types, sponsored entries outside the fixture, a nonzero native balance needing special handling, `numSponsoring > 0`, unexpected flags, a Soroban/contract account, frozen or unauthorized USDC, liabilities, stale/partial account inventory, or any unknown entry type. Do not guess from an incomplete account response. The MVP is a narrow compiler, not a general Stellar account recovery product.

Do not execute sponsor-only top-up/revoke “graduation” in v1. It leaves the agent alive and funded, has a different authority model, can transfer spending power to a compromised agent, and would dilute the cooperative closeout demo. It can be reconsidered only after operator evidence and a separate threat model.

## Architecture

### Single Rust binary

One Cargo package produces one `sponsorsafe` binary. Its `core` modules own reserve accounting, snapshot completeness checks, pause decisions, closeout eligibility, canonical transaction/acknowledgment hashes, and proof verification. Core functions have no network access, private keys, UI state, or mutable database. Public inputs and outputs use a versioned JSON schema with deterministic serialization. The `tx`, `rpc`, `store`, `gate`, and `http` modules are the only side-effecting boundaries.

Core types:

- `NetworkContext { network_id, passphrase_hash, ledger_sequence, captured_at }`.
- `AccountSnapshot { account_id, balance_stroops, sequence, flags, thresholds, signers, num_sponsoring, num_sponsored, entries, ledger_sequence }`.
- `TrustlineSnapshot { asset_code, issuer, balance, limit, buying_liabilities, selling_liabilities, authorized, clawback_enabled, sponsor }`.
- `CloseoutRequest { agent, asset, issuer, destination, snapshot_hash, ledger_bounds }`.
- `ApprovalBinding { network_id, passphrase_hash, agent, asset_code, issuer, destination, snapshot_hash, policy_hash, plan_hash, inner_xdr_hash, fee_source, inner_fee_stroops, max_inner_fee_stroops, fee_bid_stroops, max_fee_stroops, unsigned_outer_payload_hash, sequence, operation_sources, ledger_bounds }`.
- `OperatorAcknowledgment { binding_hash, approver_label, acknowledged_at }`.
- `SubmissionPolicy { allowed_agent, paused, max_inner_fee_stroops, max_fee_stroops, closeout_permit: Option<CloseoutPermit> }`.
- Adapter-only `CloseoutPermit { binding: ApprovalBinding, agent_signed_inner_xdr, state, signed_outer_xdr_private }`, where `state` is `prepared`, `reserved`, `signed`, `dispatching_unknown`, `included_own`, `included_external`, `included_failed`, `validation_failed`, `voided_local_only`, or `expired`. The private signed outer XDR may be stored locally with mode `0600` for byte-identical recovery and is never returned, logged, or exported; it is not passed into the pure core or public JSON. `needs_review` is represented as a recovery/verification outcome rather than a terminal permit state.
- `SubmissionDecision::{Allow, DenyPaused, AllowCloseoutPermit, DenyPolicy, NeedsReview, InvalidXdr}`, `CloseoutPlan`, `Blocker`, and `ProofBundle`, each with stable reason codes and schema versions.

Core functions are deterministic and side-effect free: `inspect(snapshot) -> ExposureReport`, `evaluate_submission(policy, inner_xdr, unsigned_outer_payload, current_state) -> SubmissionDecision`, `plan_closeout(snapshot, request) -> Result<CloseoutPlan, Vec<Blocker>>`, `verify_acknowledgment(binding, acknowledgment, current_state) -> Result<(), Blocker>`, and `verify_proof(bundle, transaction_meta, fetched_state) -> VerificationResult`.

Unknown fields or entries, inconsistent sponsorship counts, unsupported signer configuration, wrong network, stale state, and mismatched hashes fail closed as `NeedsReview` or a typed error. Base reserve is read from current network data, not hard-coded. Any displayed XLM amount is derived from the observed base reserve and recorded sponsorship units; the demo must not assume “1.5 XLM” until its testnet fixture confirms those values.

### Transaction and ledger adapter

The binary exposes a deliberately small local JSON interface and commands:

- `demo --fixture`
- `pause --agent <G...>`
- `closeout preview --agent <G...> --asset USDC:<issuer> --destination <G...>`
- `closeout submit --plan <path>`
- `proof verify <bundle>`

Use one concrete adapter implementation behind small module functions rather than a broad plugin framework. The agent supplies signed inner XDR; the adapter verifies its exact operation/source/asset/amount/sequence/ledger bounds and that signatures meet the required thresholds. SponsorSafe never signs as the agent. In the testnet MVP, the sponsor key is read only by the local process from an ignored environment/file and signs the outer fee-bump after the local acknowledgment matches the exact binding. A future external signer can replace this function after the hackathon. A pause gate must be checked in the serialized adapter path immediately before outer signing/submission; UI-only pause logic does not count.

The agent secret is never held by SponsorSafe: v1 imports the agent-signed inner XDR. The disposable sponsor secret is read only by the local process from an ignored local secret file or environment and is never passed to core functions, the browser, logs, or the proof bundle. Production HSM/KMS support is not in v1. A signed outer fee-bump may be persisted only in the locked, ignored local permit store for byte-identical crash recovery; it is never returned, logged, or exported. An ambiguous submit response is `SubmissionUnknown`, not success or failure; resolve it by inner and outer hashes and inspect the included envelope/fee source.

### Embedded local incident console

One embedded static HTML/CSS/vanilla-JavaScript page renders the same versioned JSON: account exposure, inner/outer transaction distinction, pause boundary, closeout blockers, local acknowledgment hash, fee bid/cap, and final proof. It contains no reserve math or transaction policy. It has a sanitized offline fixture for judge rehearsal. The Rust server serves the page and JSON API from the same localhost port. The page marks every state as `fixture`, `testnet live`, `simulated`, or `verified from fresh ledger` and never labels a dry-run reserve amount as recovered.

## Full Orbit fit and reproducibility

Full Orbit has no required theme, but its official pages require an open repository, a Stellar testnet or mainnet artifact with public transaction hashes or contract IDs, and clear run instructions. Judges clone, build, and run submissions; anything they cannot confirm counts as not done. The repository therefore includes one secret-free offline fixture command and a separate disposable live-testnet script whose local-secret requirements are explicit. The resources page centers Protocol 30 “Bell”; SponsorSafe records Protocol 30 compatibility without adding a smart-account or ML-DSA feature that would create a second authorization model.

The official ideas page lists shielded pools/mixers, x402 paywalls, agent registries/marketplaces, ZK KYC, proof-of-reserves demos, and Battleship/poker as repeated categories. SponsorSafe’s distinct sentence is: **“With agent cooperation, SponsorSafe compiles and lands one exact sponsored-account closeout, then reconciles the public transaction evidence and reserve-entry change; its pause controls only the treasury path it owns.”** A generic pause or reserve dashboard is not sufficient.

### Post-hackathon product path

The open-source engine, CLI, schema, and verifier remain the core. A hosted service is a later hypothesis: controlled treasury signing integrations, organization controls, audit retention, team approvals, signer-service integrations, and fleet workflows. Do not build billing, tenant management, alerting, or a broad dashboard before operators confirm repeated use and budget. The likely startup value would come from being embedded in the treasury signing path and retaining trustworthy operational evidence, not from the closeout planner alone.

## Correctness and security invariants

1. **Scoped pause:** ordinary new submissions through this adapter are denied after acknowledgment. The only exception is one exact, separately acknowledged closeout permit; report in-flight, previously signed, and third-party fee-bump limitations.
2. **Complete snapshot:** pagination/completeness, ledger freshness, account identity, network, signer thresholds, sponsorship relationships, trustline authorization, liabilities, and supported entry types are checked before planning. The canonical fixture requires `numSponsoring=0`, `subentry_count=1`, exactly one ordinary USDC trustline, no offers/data/extra signers/pool-share trustline/claimable balance naming the agent, and `numSponsored=3` with all sponsor fields equal to the sponsor; RPC raw entries supplement but cannot enumerate an account by themselves.
3. **Authority:** the closeout inner transaction must have valid signatures meeting the maximum threshold required by its operations; an explicit local operator acknowledgment separately binds consent to the exact transaction and snapshot. This v1 acknowledgment is not an authenticated corporate identity or cryptographic approval.
4. **Exact binding:** acknowledgment binds network, passphrase, agent, asset/issuer/destination, snapshot hash, policy hash, plan hash, canonical inner XDR hash, sponsor fee source, exact inner fee, outer fee bid, maximum allowed fee, canonical unsigned outer-payload hash, sequence, operation sources, and finite `PreconditionsV2.ledgerBounds`. Any change invalidates acknowledgment.
5. **Fee correctness:** read base fee from the latest Horizon fee stats at preview and reservation. For `n` inner operations and inner fee `F`, require `F <= max_inner_fee` and outer total fee `bid >= max((n+1)*B, ceil((n+1)*F/n))` and `bid <= cap`; reject if the sponsor's available XLM after minimum reserve and selling liabilities cannot cover the bid. Re-read fee stats at reservation; if either fee minimum rises above the acknowledged inner/outer cap, expire the permit. Do not hard-code a fee amount.
6. **Threshold correctness:** Payment and ChangeTrust require medium authorization and AccountMerge requires high authorization; require signer weight to meet `max(low, medium, high)` for the transaction, reject duplicate/unused signatures, and verify the sponsor outer signature meets its low threshold. The v1 fixture provisions all required thresholds at or above 1.
7. **Atomicity:** the three demo operations are submitted in one inner transaction; no plan claims an intermediate trustline-removal or partial sweep state. If the transaction fails, show the failure and verify no operation effect was committed; fees and sequence behavior are reported from testnet evidence.
8. **No reserve fabrication:** the planner calculates from observed base reserve and itemized entries. It distinguishes the sponsor's reserve requirement from liquid XLM or asset balances.
9. **Asset safety:** the USDC destination is explicit, differs from both agent and sponsor, and has the exact authorized issuer trustline and capacity. Transfer precedes `ChangeTrust(0)`. The v1 snapshot has exactly zero native XLM; a nonzero native balance at planning invalidates the permit. A zero USDC balance omits the Payment. Nonzero liabilities, frozen/unapproved state, or unknown asset behavior block planning. Any balance, sequence, entry, sponsor capacity, destination authorization, or limit drift observed before signing invalidates the permit.
10. **No implicit value movement:** no top-up, conversion, sweep to an inferred destination, or sponsor-only revoke. Every closeout destination and amount is shown and explicitly acknowledged.
11. **Consistency evidence:** a consistency bundle is `verified` only after transaction inclusion and operation-result/metadata confirm the exact asset payment and actual outer fee; transaction metadata attributes sponsor counter changes at that ledger; fresh reads confirm source-account absence and final sponsor reserve requirement. It is a provider-attested consistency record, not a trustless or independent attestation, and cannot prove pause behavior, operator identity, snapshot completeness beyond the fetched evidence, or absence of external fee sources. A raw before/after destination balance difference alone is insufficient. A dry-run is labeled `simulated`.
12. **Secret handling:** secrets never enter the core, browser, log, JSON result, proof bundle, or committed fixture.

## Proof bundle

```json
{
  "schema_version": "1.0",
  "engine_version": "...",
  "network": "testnet",
  "captured_ledger": 0,
  "snapshot_hash": "...",
  "policy_hash": "...",
  "inner_xdr_hash": "...",
  "outer_fee_source": "G...",
  "fee_bid_stroops": 0,
  "max_fee_stroops": 0,
  "unsigned_outer_payload_hash": "...",
  "outer_envelope_hash": "...",
  "actual_fee_paid_stroops": 0,
  "ledger_bounds": { "min_ledger": 0, "max_ledger": 0 },
  "decision": "allow_before_pause | deny_paused | allow_closeout_permit | closeout_blocked | closeout_submitted | external_inner_inclusion",
  "blockers": [],
  "plan_hash": "...",
  "inner_envelope_xdr": "...",
  "included_outer_envelope_xdr": "...",
  "transaction_result_xdr": "...",
  "transaction_meta_xdr": "...",
  "submitted_transaction_hash": "...",
  "final_ledger": 0,
  "final_state_hash": "...",
  "verification": "verified | simulated | needs_review"
}
```

The verifier recomputes hashes from included inner/outer envelope, result, metadata, and final-state reads. A plain JSON hash is not tamper evidence by itself; v1 calls this a **consistency bundle**, not an independent attestation. Pause denial is an off-chain adapter decision receipt; it is not an on-chain event. Exclude secrets and any sensitive signed payload from public export; only the public, non-secret agent-signed inner envelope and included public chain data may be exported.

## Test strategy

### Pure engine tests

Use deterministic JSON snapshots for the canonical fixture and fail-closed cases. Assert reserve units from enumerated entries, network-derived base-reserve math, correct agent/fee-source distinction, stable reason codes, exact operation order, approval invalidation after each bound value changes, and no plan for unsupported state. Include zero balance (omit Payment), nonzero balance with authorized destination (Payment first), unauthorized/no destination trustline, liabilities, extra entry, `numSponsoring > 0`, missing signer weight, unknown signer type, wrong network, stale ledger, and inconsistent counters.

Use focused table-driven tests for deterministic hashes and “every emitted plan meets every supported precondition.” Include a nonzero-threshold canonical fixture, an explicit zero-threshold unsupported case, one-live-per-agent/sequence enforcement, and the fact that local void cannot revoke an agent-signed inner XDR. Do not add property-testing or mutation-testing dependencies to the hackathon v1; defer broader property/fuzz/mutation coverage until the live vertical slice is complete.

### XDR, adapter, and pause tests

- Round-trip canonical inner transaction and fee-bump XDR fixtures and verify network, source, sequence, operation sources, destination, asset issuer, amount, `PreconditionsV2.ledgerBounds`, fee bid, fee cap, and signatures.
- Verify sponsor signatures meet the low threshold and agent inner signatures meet `max(low, medium, high)` for the operations; require a minimal signer set, reject duplicate/unused signatures, unexpected signer types, muxed accounts, memo, extra signers, extensions, changed preconditions, explicit operation sources, and envelope fields outside the bound plan. Provision the canonical fixture with every required threshold at or above 1; test zero-threshold accounts as an explicit unsupported or separately classified case.
- Verify the pause lock serializes acknowledgment against adapter requests. Ordinary requests accepted after acknowledgment are denied. One exact, separately acknowledged closeout permit may pass while paused; altered, expired, or replayed requests are denied. A request reserved before pause acknowledgment is in-flight, not retroactively denied.
- Persist a write-ahead permit state with an exclusive lock and atomic fsync; crash/restart at `reserved`, `signed`, and `unknown` and allow only exact-envelope recovery. Never return a signed outer fee-bump to callers.
- Resolve unknown submissions using both inner and outer hashes and inspect the actual included envelope to distinguish sponsor-paid from third-party fee-bumps.
- Enforce outer fee cap, inner operation fee requirements, nonzero maximum ledger bound, and fee-bump minimum against the exact envelope.
- Inject a failure in operation 2 or 3 into a test harness and assert no partial ledger effects; compare actual failed-testnet transaction fee/sequence handling before the README makes a claim about it.
- Test unknown submit response by resolving the transaction hash against a fresh network read.

### CLI, UI, and proof tests

- Contract tests for versioned JSON, stable exit codes, redaction, and `NeedsReview`.
- Offline path: inspect fixture -> successful controlled fee-bump evaluation -> pause -> denied new request -> closeout dry-run -> tamper approval -> proof verification failure.
- One browser-level smoke test confirms pause wording, signer requirement, ordered plan, accessible controls, and `simulated` versus `verified` labels.
- Proof tests mutate included XDR/result/meta, destination amount, actual outer fee, ledger bounds, final account state, and network and require a verification failure. A testnet proof attributes payment and sponsor changes to included transaction metadata, then checks final state from fresh reads at or after inclusion.

### Testnet acceptance gate

Using disposable keys and a pre-provisioned test fixture:

1. Read sponsor, agent, single approved destination, base reserve, sponsorship counts, USDC issuer, trustline and ledger sequence.
2. Send one ordinary USDC payment through the sponsor fee-bump adapter; record the transaction hash and confirm asset amount and outer fee source.
3. Pause and show an ordinary new request is denied by the adapter. Do not claim other sources are blocked.
4. On a fresh fixture, show sponsor-only revoke preflight returns `LowReserve`; keep any actual failed submission in a separate disposable experiment.
5. Agent-sign the exact ordered Payment (if nonzero) -> `ChangeTrust(0)` -> `AccountMerge` inner transaction with signer weight meeting the maximum required threshold; record the separate one-shot closeout permit and local acknowledgment for its exact fee bid/cap, unsigned outer payload, and ledger bounds; fee-bump and submit while ordinary submissions remain paused.
6. From included inner/outer envelope and result/meta XDR, verify exact USDC payment, actual fee, and sponsorship changes. From fresh RPC/Horizon reads at or after inclusion, verify source absence and final sponsor requirement. Resolve by both inner and outer hashes; report any winning third-party fee-bump as external. Publish explorer links and sanitized snapshots.
7. Run negative testnet cases for missing agent signature, stale sequence/balance, destination lacking the exact trustline, nonzero trustline liability, and an extra unsupported subentry. Each must block or fail atomically with no false proof.

Do not claim the happy path is proved until it succeeds on the target testnet. Keep an offline fixture-backed replay as a demo fallback, clearly labeled as fixture, and keep the real hash visible in the README.

## Hackathon story and success criteria

### 45-second hook

“A sponsored Stellar account can have zero XLM and still hold USDC while its sponsor pays transaction fees. SponsorSafe shows the exact limit of that treasury control, then closes the account atomically when the agent's required signers cooperate—and produces a consistency bundle for the sponsor's reserve requirement change.”

### 60-second judge demo

1. **0–10s:** Show the zero-XLM agent, USDC balance, sponsored account/trustline, observed reserve exposure, and the approved destination.
2. **10–20s:** Show the pre-recorded, verified earlier testnet fee-bumped payment and its transaction hash. Identify the inner USDC transfer and outer treasury XLM fee; this is a separate transaction from the later closeout sweep and keeps the demo deterministic.
3. **20–30s:** Show the zero-XLM revoke preflight blocker, pause ordinary treasury submissions, and demonstrate a new ordinary request is denied. State that other fee sources are not blocked.
4. **30–45s:** Review the agent signature requirement and the exact atomic Payment -> `ChangeTrust(0)` -> `AccountMerge` plan. A separately acknowledged one-shot closeout permit is the only submission allowed while paused.
5. **45–60s:** Show the separate closeout transaction hash, payment and actual fee from included result metadata, source-account absence, fresh sponsor counter/minimum-balance delta, and `proof verify: PASS` for the consistency bundle.

Success means a cold judge can run the documented command, understand the scope in 30 seconds, see a real testnet closeout, verify hashes and post-state, and reproduce the decision path offline. A fixture-only closeout is not a working-product pass.

## Research sources

- [Stellar delegate spending](https://developers.stellar.org/docs/tools/cli/agent-cli/guides/delegate-spending): zero-XLM sponsored-agent pattern, fee-bump control, and revoke/`LowReserve` behavior.
- [Sponsored reserves](https://developers.stellar.org/docs/build/guides/transactions/sponsored-reserves): reserve formula, sponsorship accounting, and revoke mechanics.
- [Account merge result codes](https://developers.stellar.org/docs/data/apis/horizon/api-reference/errors/result-codes/operation-specific/account-merge): merge blockers and account sponsorship boundary.
- [Stellar operation reference](https://developers.stellar.org/docs/learn/fundamentals/transactions/list-of-operations): operation authorization and thresholds.
- [Fee-bump transactions](https://developers.stellar.org/docs/build/guides/transactions/fee-bump-transactions): inner transaction/outer fee source boundary.
- [SignerReach Reserve](https://github.com/signerreach/reserve), [ReserveOps Web](https://github.com/Plinger/reserveops-web), [ReserveOps API](https://github.com/Plinger/reserveops-api), and [Cavos Reserve](https://github.com/cavos-labs/reserve): adjacent product scope, checked in the Browser research saved with this project.
