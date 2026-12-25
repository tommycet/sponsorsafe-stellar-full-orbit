# Stellar Hacks: Full Orbit — extracted requirements (Dec. 25, 2026)

Sources: [detail](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail), [resources](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/resources), [ideas](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas)

- Submission deadline: Dec. 29, 2026 at 20:00 UTC; prize pool $10,000 in XLM.
- Judging: Working product 30, Innovation 25, Market fit 25, Code quality 20.
- Eligibility: public GitHub/GitLab/Bitbucket repo, clear README and run instructions, something that runs on Stellar testnet or mainnet, contract IDs or transaction hashes for verification. Demo video optional.
- Versions on the resource page: Protocol 30 Bell, Stellar CLI 30.0.1, Soroban Rust SDK 30.0.0, JS SDK 17.4.0, Node 22.12+.
- The 2026 toolkit includes MPP and x402 agent payments, smart-account delegated auth/passkeys, CCTP/LayerZero/Axelar, tokenized assets, private payments/ZK, several oracles, and Stellar Registry.
- Idea prompts explicitly include agent wallets with daily budgets/merchant allowlists, agent payment dashboards, and cross-chain treasury agents. The page says shielded pools/mixers, x402 paywalls, agent registries/marketplaces, ZK KYC gates, proof-of-reserves demos, and game clones already appear often.

## Implication for product choice

Avoid shipping only a generic agent wallet, dashboard, or paywall. Use those primitives inside a vertical with a new economic mechanism. A promising wedge is **agentic order-to-cash escrow**: a buyer's agent funds an SLA/milestone escrow; a service agent delivers an API result or work artifact; a Soroban contract validates signed receipt/attestation and automatically releases, refunds on timeout, and records a verifiable payment receipt. A merchant dashboard can reconcile invoices and recurring agent jobs. This maps to the hackathon's agent payments and smart-account features while creating a concrete buyer/seller workflow.
