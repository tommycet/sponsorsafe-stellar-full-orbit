# SponsorSafe Full Orbit go/no-go

Decision: **Proceed to development only behind the live testnet gate; do not add a smart-account or Protocol 30 feature.** SponsorSafe is eligible and distinct from the repeated categories on the official ideas page, but it is not ready for a blind build. The first live closeout must land before the console, durable permit system, or product polish expands.

## Why it fits

Full Orbit has no required theme or technology. It asks for an open repository, something running on Stellar testnet or mainnet, public transaction hashes or contract IDs, and clear run instructions. SponsorSafe fits Payments, Stablecoins, Rust, and AI-agent infrastructure. Its load-bearing Stellar primitive is classic sponsored reserves plus fee-bumped transactions, with an agent-authorized closeout that removes the sponsored account and trustline atomically.

The official ideas page says repeated projects include shielded pools/mixers, x402 paywalls, agent registries/marketplaces, ZK KYC gates, proof-of-reserves demos, and Battleship/poker clones. SponsorSafe is outside that list. The distinction disappears if the demo becomes a generic pause button, reserve dashboard, or agent spending-limit wallet. The pitch must lead with the sponsored-account lifecycle and the exact Payment → ChangeTrust(0) → AccountMerge closeout.

## Why it is still risky

The official judges clone, build, and run submissions, check on-chain references, and treat unconfirmable claims as not done. A fixture-only closeout, manually assembled XDR, hidden secret, or missing hash will cost the Working Product score. Market fit is still a hypothesis: the user is a wallet, treasury, or agent-platform operator, but no operator interview or usage count has been established.

The resources page centers Protocol 30 “Bell” and lists newer smart-account, x402/MPP, cross-chain, ZK, oracle, DeFi, and AI tooling. Adding ML-DSA or a smart-account path would create a second authorization and fee model before the classic path is proven. Record Protocol 30 compatibility and current tool versions; keep the feature scope classic and cooperative.

## First eight-hour acceptance test

1. Create a fresh Protocol 30 testnet fixture through a documented script: sponsor, classic `G...` agent, zero native XLM, one sponsored USDC trustline, nonzero exact USDC balance, and a distinct destination with an authorized USDC trustline and headroom.
2. Submit one ordinary treasury fee-bump and record success; pause the adapter and show the next ordinary request denied before sponsor signing.
3. Import an agent-signed inner transaction with exact operations `Payment? → ChangeTrust(0) → AccountMerge`, absent operation sources, correct sequence, finite bounds, and required signer weight.
4. Sponsor-sign only the outer fee-bump, submit, and fetch public result/meta.
5. Require all of: successful transaction; agent account absent; agent trustline absent; destination increased by exactly the bound USDC; sponsor `numSponsoring` decreased by exactly the fixture’s three entries; actual fee within cap; and fresh reads consistent with the included metadata.

Kill or reframe the product if this transaction is not included by the hard gate, if reserve accounting differs, or if success requires funding the agent, SponsorSafe signing the inner transaction, extra signers, or manual XDR surgery outside the binary. The fallback claim is a signed closeout compiler/preflight tool; it must not be presented as a working closeout product.

## Conditional judgment

| Criterion | Score | Condition |
|---|---:|---|
| Working product | 21/30 | Real closeout, denied ordinary request, public hash, and one-command judge path |
| Innovation | 17/25 | Authority-aware sponsored-account lifecycle and consistency bundle are demonstrated |
| Market fit | 14/25 | Operator pain is plausible but unvalidated |
| Code quality | 15/20 | Typed policy core, exact binding, durable state, and meaningful boundary tests |
| **Total** | **67/100 conditional** | Falls sharply without the live gate |
