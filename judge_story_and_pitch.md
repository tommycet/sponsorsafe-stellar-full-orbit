# SponsorSafe — judge story and pitch

## The hook

> Agent wallets show how an agent spends. SponsorSafe shows an operator how to retire a sponsored account safely.

The demo starts with one concrete fact: a Stellar agent can have **0 XLM**, still hold a USDC balance through sponsored reserves, and submit a payment through a treasury that fee-bumps it. The operator needs a clear distinction between refusing future submissions from that treasury and actually closing the sponsored account. The README must let a judge clone the repo and run the secret-free fixture path in one command.

## Story

Maya operates a Stellar treasury adapter that sponsors one agent account and a USDC trustline. The agent's job is complete. Its balance is nonzero, and the operator wants to close it without accidentally leaving a live trustline or overstating the reserve change.

Maya sees four things on one incident screen: the ledger-derived sponsorship exposure, the USDC balance in the bound snapshot and its issuer, the adapter's fee-bump boundary, and the signers required for account merge. A direct sponsor-only revoke is blocked by the zero-XLM reserve precondition. She pauses ordinary requests through her treasury adapter and the next ordinary request is denied. Then, because the agent's required signer is available, she creates one closeout permit and locally acknowledges its exact inner XDR, fee bid/cap, and ledger bounds; the agent signs the inner transaction and the sponsor separately signs the outer fee-bump. Any balance or sequence drift invalidates the permit. The included transaction result attributes the payment amount, while fresh ledger reads confirm source-account absence and sponsor accounting change.

When the agent signer is missing or uncooperative, the correct product result is “treasury path paused; closeout blocked.” SponsorSafe does not claim global containment or force recovery. Its output is a provider-attested consistency bundle, not a trustless proof.

## 60-second judge script

**0–10 seconds — the account.** “This zero-XLM Stellar agent still holds USDC. Its account and trustline are sponsored, and Maya's treasury has been paying its fees.” Show the actual balances, issuer, ledger, and reserve calculation.

**10–20 seconds — verified before-state.** Show the pre-recorded, verified testnet USDC payment hash. Point to the inner USDC amount and the outer XLM fee-bump source as separate fields; this keeps the 60-second demo deterministic.

**20–30 seconds — control boundary.** “A revoke isn't the same as closing the account.” Show the tested `LowReserve` preflight. Pause ordinary submissions through the treasury adapter; send another ordinary request and show `DenyPaused`. State plainly that this does not block another fee source or recall an already submitted transaction.

**30–45 seconds — cooperative closeout.** Show the agent's required authorization and the exact `Payment -> ChangeTrust(0) -> AccountMerge` order in one inner transaction. Create one exact closeout permit and locally acknowledge the inner XDR hash, fee bid/cap, and ledger bounds. This is the only transaction allowed while paused. Explain that the v1 acknowledgment does not authenticate an organization or operator identity.

**45–60 seconds — consistency check.** Submit and show the transaction hash. Verify the exact USDC amount and actual fee from included transaction result/metadata; fetch fresh state to show the missing source account and sponsor accounting delta, then run `proof verify: PASS for the consistency bundle`.

## Why this fits the rubric

- **Working product:** one real end-to-end testnet closeout plus an offline replay, with hashes and state reads a judge can verify.
- **Innovation:** a narrow lifecycle compiler that reasons about authority and produces a provider-attested consistency bundle for post-closeout sponsor accounting; novelty is modest and must not be inflated into a new protocol primitive.
- **Market fit:** a credible treasury/wallet/agent-platform workflow, with demand still unvalidated. One operator interview or workflow artifact would strengthen this more than another dashboard feature.
- **Code quality:** one typed Rust policy engine, explicit unsupported-state blockers, exact transaction binding, and no duplicate TypeScript reserve rules.

## Story discipline

Say “new submissions through this treasury adapter,” never “the agent is frozen.” Say “reduced sponsor reserve requirement” only after fresh ledger verification; do not say XLM was paid back to the sponsor. Say “cooperative closeout” and display the required agent signer. Keep the product to one agent and one trustline in v1, and describe all extra account shapes as unsupported until separately implemented and tested.
