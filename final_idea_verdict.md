# Final idea verdict: SponsorSafe

Research date: 2026-12-26. This verdict incorporates direct reads of the four official Full Orbit pages, the competition research saved in this workspace, serial Muse reviews, and independent architecture/judge reviews.

## Decision

Build **SponsorSafe: Cooperative Closeout for Stellar Sponsored Accounts**.

> Through its treasury-controlled adapter, SponsorSafe denies ordinary fee-bumps while paused, then permits one exact, locally acknowledged closeout when the agent's required signers cooperate. Anyone holding a valid signed inner transaction can fee-bump it elsewhere.

The product is a deterministic operator tool, not an agent wallet. Its unique claim is authority-aware closeout planning and a provider-attested consistency bundle across sponsored account and trustline entries. The pause is a supporting treasury-path control.

The official-page audit keeps it eligible but raises the evidence bar: the repository must run on Stellar, expose public hashes, and give judges a clear one-command path. The resources page points builders at Protocol 30 “Bell”; SponsorSafe will record Protocol 30 compatibility and current CLI versions without adding a smart-account or ML-DSA feature that would create a second authorization model. The ideas page explicitly names shielded pools, x402 paywalls, registries, ZK KYC, proof-of-reserves, and Battleship/poker as repeated categories. SponsorSafe is outside that list, but a generic reserve dashboard would still look ordinary.

## Why this is the best current pick

Among the ideas researched for Full Orbit, this has the clearest one-minute Stellar-native failure and an executable N=1 story. A zero-XLM classic agent can hold USDC through sponsored reserves while the operator pays its transaction fees. `RevokeSponsorship` and account closeout are different operations. A sponsor's fee-bump refusal controls only its own submission path. If the agent cooperates, an agent-authorized inner transaction can attempt an atomic sequence: transfer the USDC balance in the bound snapshot to an explicit authorized destination, delete the empty trustline, then merge the zero-XLM account. The live closeout and reserve-count changes must be demonstrated on testnet before they are presented as working behavior.

This is more distinctive than the crowded public directions in the scan: generic agent wallets, payment dashboards, x402/MPP, and reserve inventory. SignerReach Reserve is adjacent reserve/fee preflight for signer changes; ReserveOps is adjacent read-only sponsored-reserve inventory; Cavos Reserve handles reserve/fee payment. These do not establish that every part of the lifecycle wedge is unoccupied, and DoraHacks' private build list prevents a definitive duplicate check.

The startup path is plausible only if wallet, treasury, or agent-platform operators repeatedly need sponsored-account offboarding and value a signing-path integration plus durable audit evidence. No operator interviews, account counts, or paid pilots have been established. A closeout planner by itself is copyable and may be too episodic to support a standalone SaaS.

## Protocol decision and boundary

The default closeout flow is **not** top-up -> revoke sponsorship -> merge. Sponsor-only revocation and cooperative account decommissioning have different end states.

- **Cooperative decommission, v1:** exact USDC `Payment` if nonzero -> `ChangeTrust(limit=0)` -> `AccountMerge`, as one agent-signed inner transaction wrapped by the treasury fee-bump. One approved destination with the exact issuer trustline receives both the USDC and the account merge. The bound snapshot starts at zero native XLM, and the agent signature weight must meet the maximum threshold required by the operations. Any incoming native balance at inclusion is recorded as an actual merge delta; any drift observed before signing invalidates the permit. Any failure must leave no partial ledger effects; the network fee and sequence behavior must be measured, not guessed.
- **Sponsor-only graduation/detach:** excluded from v1. It top-ups and revokes sponsorship but leaves a live funded account. That is not an emergency stop and can give a compromised agent more spending power.
- **Missing, compromised, or refusing agent signer:** SponsorSafe can deny new requests through its own adapter. It cannot force the sweep, trustline deletion, or merge. Reserves may remain committed and another fee source may submit a signed inner transaction.

Reserve language must be exact. A successful closeout can reduce the sponsor's recorded reserve requirement; it does not send the reserve amount back as XLM. Show the base reserve and ledger-derived sponsorship counts, and only state an exact reduction after testnet verification.

## Weighted judgment

| Criterion | Conditional target | Evidence required for target |
|---|---:|---|
| Working product / 30 | 21 | One real fee-bump, one denied ordinary request, one permitted closeout, fresh-state consistency evidence, and reproducible offline path |
| Innovation / 25 | 14 | Authority-aware atomic lifecycle and reserve consistency bundle; generic reserve math and fee-bump pause are documented patterns |
| Market fit / 25 | 12 | Concrete operator pain is plausible, but no direct demand evidence exists |
| Code quality / 20 | 15 | Small Rust safety core, typed blockers, one source of policy, and meaningful boundary/consistency tests; scope remains high-risk |
| **Total / 100** | **62** | Conditional target after live closeout, crash/replay, fee-bound, and consistency-bundle tests pass |

Across Muse and independent judge reviews, the credible target range is **64–68 conditional** if the team ships the promised live flow and durability tests. Muse's latest implementation audit scores the current fixture-only branch at **35/100**, rising to **64–68** only after the live closeout and a thin pause/permit demo pass. The upper end requires the live spike, fee/threshold checks, crash recovery, consistency-bundle verification, and one-command judge path. Without a successful testnet closeout, the working-product score falls materially. A flawless, reproducible demo could be finalist quality; the evidence does not support calling it a likely winner. Market fit, testnet reliability, and the agent-cooperation dependency remain the main uncertainties.

## Exact 60-second judge demo

1. **0–10s:** Show one zero-XLM agent with a USDC balance, one sponsored trustline, the exact issuer, approved destination, and ledger-derived sponsor exposure.
2. **10–20s:** Show the pre-recorded, verified earlier testnet USDC payment and its transaction hash, labeling its inner asset transfer separately from the outer XLM fee-bump. This is a different transaction from the later closeout sweep and keeps the demo deterministic.
3. **20–30s:** Show why the zero-XLM revoke preflight is blocked; pause ordinary submissions and send a new request to show `DenyPaused`. Say: “This denies ordinary requests through this adapter; it cannot block another fee source.”
4. **30–45s:** Show the required agent signature and the ordered atomic Payment -> `ChangeTrust(0)` -> `AccountMerge` plan. Issue one exact closeout permit, and locally acknowledge its inner XDR, fee bid/cap, and ledger bounds. Make clear the v1 acknowledgment is local, not authenticated.
5. **45–60s:** Show the separate closeout transaction hash, swept amount and actual fee from included result metadata, agent account absence, fresh sponsor reserve-accounting delta, and `proof verify: PASS`.

The first claim is cooperative account retirement, not theft prevention. Do not use “global kill switch,” “recovers 1.5 XLM,” or “protects 500 agents” without evidence.

## Sources

- [Stellar delegate-spending guide](https://developers.stellar.org/docs/tools/cli/agent-cli/guides/delegate-spending)
- [Stellar sponsored-reserves guide](https://developers.stellar.org/docs/build/guides/transactions/sponsored-reserves)
- [Account merge result codes](https://developers.stellar.org/docs/data/apis/horizon/api-reference/errors/result-codes/operation-specific/account-merge)
- [Stellar operation reference](https://developers.stellar.org/docs/learn/fundamentals/transactions/list-of-operations)
- [Fee-bump transactions](https://developers.stellar.org/docs/build/guides/transactions/fee-bump-transactions)
- [SignerReach Reserve](https://github.com/signerreach/reserve), [ReserveOps Web](https://github.com/Plinger/reserveops-web), [ReserveOps API](https://github.com/Plinger/reserveops-api), and [Cavos Reserve](https://github.com/cavos-labs/reserve)
