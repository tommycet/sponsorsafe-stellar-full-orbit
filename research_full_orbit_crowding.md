# Stellar Hacks: Full Orbit — public submission crowding scan

Research date: 2026-12-25. Search/fetch source: TinyFish. DoraHacks build pages are public examples; the hackathon build list itself is marked private.

## Requirements confirmed

- Detail: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail
- Resources: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/resources
- Ideas: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas
- Rules: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules
- Deadline shown: 2026-12-29 20:00 UTC; prize pool $10,000 in XLM.
- Judges score Working product 30, Innovation 25, Market fit 25, Code quality 20.
- Public source repo + README/run command; working testnet/mainnet artifact; contract IDs or transaction hashes required; only work done during submission period is scored.
- Current stack: Protocol 30 Bell; CLI 30.0.1; Soroban Rust SDK 30.0.0; JS SDK 17.4.0; Node 22.12+.

## Crowded public directions

| Direction | Existing public examples |
| --- | --- |
| Agent spend caps / smart-account policies | PayLeash https://dorahacks.io/build/55536; Apogee https://dorahacks.io/build/56106; Bridle https://dorahacks.io/build/54469; Quantum-Safe Agent Session Vault https://dorahacks.io/build/54497; Halyard https://dorahacks.io/build/56138/milestones |
| x402/MPP middleware, paywalls, agent discovery | Orbit402 https://dorahacks.io/build/55059; Lodestar https://github.com/Stellar-Ecosystem/lodestar/blob/main/README.md; OrbitPay https://dorahacks.io/build/54410; Agentic Bay https://dorahacks.io/build/53906 |
| Escrow / conditional payment / proof of delivery | Pay-Agent https://dorahacks.io/build/54503; OrbitEscrow https://dorahacks.io/build/55510/milestones; OrbitProof https://dorahacks.io/build/54591; x402 Orbit Bridge https://dorahacks.io/build/54552; Even dispute panel https://dorahacks.io/build/55743 |
| Privacy wallets / confidential payments / ZK credentials | Vellum https://dorahacks.io/build/56168/milestones; ShadowWire https://dorahacks.io/build/46460/milestones; Stella https://dorahacks.io/build/46426/milestones; Covenant https://dorahacks.io/build/46020 |
| RWA collateral / DeFi risk exits | Cairn https://dorahacks.io/build/56185; Postern https://dorahacks.io/build/55776 |
| Fiat/zkTLS anchors and cross-chain USDC | Titian https://dorahacks.io/build/55822 |
| Muxed deposit/payment gateway | BellGate https://dorahacks.io/build/55657 |
| Protocol/ops/indexer tooling | Stellar Upgrade Watch https://dorahacks.io/build/56221; PayoutDiff https://dorahacks.io/build/56160; OrbitRecon https://dorahacks.io/build/56153 |
| Invoices/payroll/reconciliation | OrbitAgent https://dorahacks.io/build/55809; BellGate; OrbitRecon; ODSS https://dorahacks.io/build/55851 |
| Streaming/metered inference | Ferrule https://dorahacks.io/build/42537; AgentRail https://dorahacks.io/build/42530; Orbit402 |

## Less crowded, but still check before building

- Sandooq (accessibility-first Arabic/English rotating savings circle): https://dorahacks.io/build/55602
- Claimloom (native claimable-balance timing verifier): https://dorahacks.io/build/54987
- Consumer or enterprise workflow built around a specific user group may score better than another protocol wrapper, provided the feature is genuinely distinct and live on testnet.

## Source-grounded product implication

Do not pitch generic "agent wallet + caps", "x402 marketplace", "conditional escrow", "privacy wallet", or "RWA vault". If using these primitives, anchor them in a narrow workflow with an additional mechanism (for example, accessibility, regulated fund operations, or a verifiable accounting/compliance process) and show a working end-to-end testnet flow.

