# Muse architecture debate — SponsorSafe

> **Historical architecture debate:** this four-review round concluded before the final cooperative-closeout correction. Its Rust core + thin console decision remains current; its revoke/top-up assumptions are superseded by [the final spec](docs/superpowers/specs/2026-12-25-sponsorsafe-design.md) and [the final verdict](final_idea_verdict.md).

Review run: 25 December 2026. Four reviewers were queried serially through the local muse2api gateway on a single port after refreshing the project brief. The first call timed out; subsequent judge, protocol/security, startup, and adversarial-demo reviews returned successfully.

## Shared recommendation

Keep the revised architecture: one deterministic safety core, one operator CLI, and a thin incident console that renders the core's versioned output. Do not turn the hackathon MVP into an OSS library, TypeScript adapter, separate API product, and hosted SaaS simultaneously. The hosted control plane is a roadmap, not a demo feature.

The lasting product value is a **verifiable safety decision path**: ledger snapshot + policy + signed XDR -> pause/submit decision -> revoke preflight -> hash-bound closeout plan -> independently verifiable proof bundle.

## High-impact correction: define the pause boundary honestly

The UX and pitch must not imply that SponsorSafe globally freezes an agent merely by refusing one fee-bump. It can stop transactions that depend on SponsorSafe's controlled treasury/relayer fee-bump path. A valid signed inner transaction may still be wrapped by another fee source while its sequence/timebounds remain valid.

Therefore:

- Label the first control **Pause SponsorSafe submissions** or **Pause treasury fee-bumps**, not an unconditional network-level “kill switch.”
- State the precondition clearly: the sponsor/facilitator operating SponsorSafe controls the fee-bump path shown in the demo.
- If a future version claims network-level revocation, it must demonstrate an on-chain signer/threshold change or another protocol-enforced invalidation path, preserve a recovery signer, and test pending XDR behavior. Do not imply this in v1.
- Do not claim reserve recovery until the closeout transactions have executed and final ledger state is independently read back.

This is the most important reviewer finding and should change the demo script and product language before implementation.

## Reviewer findings

### Hackathon judge

- **Verdict:** Legible if the CLI is the product and the console only visualizes its proof bundle.
- **Hook:** “Zero-XLM agents can spend USDC, but cannot safely shut down; SponsorSafe makes sponsored accounts pausable and closable without stranded reserves.”
- **Must show:** one-command end-to-end run; before/after balances and sponsor liability; explorer links; verifier rejecting a tampered plan hash.
- **Risk:** the feature is narrow and can be copied unless the product quantifies sponsor liability or operational failures.
- **Score estimate:** 78/100. This is a skeptical directional estimate, not a calibrated prediction.

### Stellar protocol/security reviewer

- **Primary flaw:** a locally refused fee-bump is only a control over the operator's own relayer path; another party may fee-bump a still-valid signed inner transaction.
- **Guardrails:** short timebounds; exact network, source, sequence, issuer, signer, and fee-source checks; bind both approvals to final transaction hash and expiry; refetch ledger state before submit; recalculate after each closeout step; unknown or stale state becomes `NeedsReview`.
- **MVP proof:** pre-pause submission succeeds through SponsorSafe; post-pause SponsorSafe refuses it; stale snapshot is refused; closeout updates final sponsorship counts and balances.
- **Score impact:** fixing the boundary and proving it protects product/code scores; leaving the claim ambiguous could cost heavily.

### Startup/product reviewer

- **Best beachhead:** agent-payment facilitators that operate many sponsored accounts and treasury fee-bumps. They have a concentrated buyer and a frequent operational workflow.
- **Moat:** the scanner and planner are copyable. A stronger position comes from sitting in the controlled signing/fee-bump path and producing audit evidence risk teams require.
- **Demand proof:** interview five operators; measure sponsored accounts, XLM locked, revoke/LowReserve incidents, time to close, prevented submissions, and weekly reuse. Three paid pilots or LOIs are stronger validation than stars or praise.
- **Pricing hypothesis:** free OSS scanner; hosted policy gate/audit log around $499/month per fleet, then usage pricing. Validate this before treating it as a real price.
- **Commercial scope cut:** start with facilitators/agent platforms; do not target custodians, payroll, wallets, and generic treasuries all at once.
- **Score estimate:** 74/100, reflecting unproven market evidence.

### Adversarial demo reviewer

- **Claims to avoid:** “we paused the agent” when only one sponsor path was stopped; “reserve recovered” before execution; “USDC fee-bump” when USDC is the inner payment and the treasury pays the XLM fee; broad claims about a competitor being read-only unless supported by its current README.
- **Proof artifact:** `proof.json` with snapshot ledger, inner-transaction hash, denial decision, LowReserve preflight, ordered closeout XDR hashes, submitted transaction hashes, final account/sponsorship state, and verifier output.
- **Cuts:** fleet dashboard, SaaS roadmap in the demo, and a Rust-architecture tour.
- **Likely judge question:** “If the attacker self-fee-bumps, what did you actually pause?”
- **Score estimate:** 68/100 if the demo overclaims; the score rises only if the boundary and proof are clear.

## Revised judge hook

> “Maya's treasury sponsors 500 zero-XLM agents. One still has a valid payment ready to submit. SponsorSafe blocks the next fee-bump sent through her treasury, explains why direct sponsorship revocation would fail with `LowReserve`, and proves the safe closeout sequence before it touches the account.”

Use a short label in product UI: **Pause this treasury's fee-bumps**. Explain that a different fee source could still submit a valid inner transaction; do not hide this in a README footnote.

## Revised proof bundle

```json
{
  "schema_version": "1.0",
  "engine_version": "...",
  "network": "testnet",
  "captured_ledger": 0,
  "snapshot_hash": "...",
  "policy_hash": "...",
  "inner_xdr_hash": "...",
  "decision": "paused_by_sponsor_policy",
  "fee_source": "G...",
  "preflight_findings": ["LowReserve"],
  "plan_hash": "...",
  "ordered_transaction_hashes": ["..."],
  "submitted_transaction_hashes": ["..."],
  "final_state_hash": "...",
  "verified": true
}
```

Final verification must fetch a fresh ledger snapshot and compare account balance, sponsored subentries, trustlines, signers, `numSponsoring`, and `numSponsored` against the plan's expected postconditions. Any unexplained drift yields `NeedsReview`.

## Architecture decision after debate

1. Keep the pure Rust engine as the sole source of safety decisions.
2. Ship one executable CLI and a thin local console over typed JSON; no FFI or duplicated TypeScript rules.
3. Make the fee-bump boundary explicit: SponsorSafe controls its own treasury's signing/submission path, not all possible fee sources.
4. Make generated closeout plans dry-run by default, hash-bound to snapshot/policy/XDR, reviewed by a human, then revalidated before each network mutation.
5. Keep the testnet acceptance proof separate from deterministic unit tests.
6. Defer hosted fleet SaaS until the OSS workflow has operator interviews and repeat-use evidence.

## Testing additions from the debate

- Safety invariant: a pause decision prevents every new SponsorSafe fee-bump; tests must not assert it blocks unrelated fee sources.
- Approval invariant: approval binds the final XDR hash, network, expiry, and snapshot/policy hashes; mutation after approval is rejected.
- Staleness invariant: revalidation detects sequence, signer, balance, trustline, or sponsorship-count drift and returns `NeedsReview`.
- Closeout invariant: no revoke/merge step is emitted or submitted while trustline balances, extra signers, claimable balances, or unknown subentries violate postconditions.
- Proof invariant: an independent verifier rejects tampered snapshots, plans, or transaction hashes.
- Acceptance test: show fee-bump through the controlled sponsor path is accepted before pause and refused afterward, then perform and verify the closeout on testnet.
