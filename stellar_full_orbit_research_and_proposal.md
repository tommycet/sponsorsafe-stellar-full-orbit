# Stellar Hacks: Full Orbit — research and project proposal

> **Decision update:** after the later Browser competition scan, the original MandateRail/AnchorCheck direction is superseded. Public projects already cover anchor diagnostics and many policy wallets. The current recommendation is **ReservePilot**, documented in [decision_audit_after_browser.md](decision_audit_after_browser.md), a sponsored zero-XLM agent lifecycle and reserve-recovery control plane.

Research checked 25 December 2026. The source notes are also split into [VC signals](research_vc_signals.md), [Hacker News and social](research_hn_social.md), [hackathon requirements](research_hackathon.md), and [Stellar primitives](research_stellar_primitives.md).

## What the hackathon rewards

The [hackathon page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail) lists a $10,000 XLM pool and scores entries on working product (30), innovation (25), market fit (25), and code quality (20). The submission must have a public repository, clear run instructions, a working Stellar testnet or mainnet deployment, and contract IDs or transaction hashes that judges can verify. The deadline shown is 29 December 2026 at 20:00 UTC.

The [resources page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/resources) asks builders to target Protocol 30 Bell (Stellar CLI 30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0, Node 22.12+). It exposes delegated smart-account authentication, passkeys, MPP and x402 payments, SAC allowances, muxed contract addresses, ZK/privacy tooling, cross-chain rails, and oracle/DeFi integrations.

The [ideas page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas) already names daily-budget agent wallets, x402/MPP dashboards, cross-chain treasury agents, paywalls, and several other common directions. The page explicitly says shielded pools, x402 paywalls, agent registries/marketplaces, ZK KYC, proof-of-reserves, and game clones have appeared many times.

## Signals from investors, builders, and users

| Source | Signal | Design consequence |
|---|---|---|
| [a16z Frontier](https://a16z.com/a16z-frontier), 22 Oct 2026 | Blockchains are becoming background infrastructure for machine-age networks; stablecoins give agents global, programmable money. | Make Stellar the settlement and policy substrate for an agent workflow, rather than making another token app. |
| [a16z, Stripe & the APIs of the Future](https://a16z.com/stripe-the-apis-of-the-future), 17 Dec 2026 | Agents are becoming API customers. The hard product problem is engineered determinism, metering, fraud control, and measurement in a stochastic system. | Build a deterministic payment and audit API around agent calls, with usage receipts and rejection reasons. |
| [a16z, B2A Economy](https://a16z.com/welcome-to-the-b2a-economy-how-agents-buy/), 23 Nov 2026 | Agents choose from small shortlists and rank products by price, reviews, and fit. | Providers need verifiable identity, price, endpoint version, and service evidence that an agent can consume. |
| [Sequoia, 2026: This is AGI](https://sequoiacap.com/article/2026-this-is-agi), 14 Jan 2026 | Long-horizon agents are becoming doers that work autonomously for long periods. | The missing layer is safe delegation and accountability, not another chat interface. |
| [Sequoia/Index/Bessemer back Ora](https://techcrunch.com/2026/12/02/sequoia-index-and-bessemer-back-oras-75m-bet-to-make-the-web-ready-for-ai-agents), 2 Dec 2026 | Agent-ready infrastructure that removes access friction attracted a $75M round; agent-optimized sites reportedly convert better. | Developer-facing standards and adapters can be a stronger wedge than a consumer agent. |
| [Insight on Stuut](https://insightpartners.com/ideas/behind-the-investment-stuut-technologies), 7 Oct 2026 | AI-native accounts-receivable execution collects invoices and payments across channels. | A concrete B2B wedge is agent spend reconciliation and proof of authorization, not a generic wallet. |
| [Insight raising-capital guide](https://insightpartners.com/ideas/raising-capital), 2 Nov 2026 | Durable growth is shown with usage, retention, cost, and revenue evidence. | The demo should expose blocked unsafe calls, receipt coverage, settlement cost, and reconciliation time. |
| [Yuno Series B announcement](https://y.uno/en/newsroom/yuno-series-b), 12 Aug 2026 | Tiger Global participated in Yuno's $45M round for an AI-native global payments operating system, with routing, fraud controls, and agentic-commerce expansion. | Financial controls, routing, and explainability are investable product surfaces around agents. |
| [HN: agentic transactions](https://news.ycombinator.com/item?id=50796130), 7 Dec 2026 | Users accept discovery automation but hesitate at unattended purchase because liability, hallucinated spend, and merchant-category controls are unclear. | Bind each payment to a human-approved, expiring mandate and a provenance record. |
| [HN: privacy and AI](https://news.ycombinator.com/item?id=50814983), 8 Dec 2026; [Personal Finance in Claude](https://news.ycombinator.com/item?id=50754686), 4 Dec 2026 | Read-only access still leaks sensitive financial context; users want minimization, sandboxing, and auditable scopes. | Store hashes/commitments on-chain and give auditors selective disclosure instead of raw prompts or balances. |
| [HN: Versine](https://news.ycombinator.com/item?id=50637120), 25 Nov 2026 | Passkeys, allowlists, and caps help, but untrusted text can still trigger a trusted payment and source provenance is missing. | Verify the origin and policy of the request before authorizing a payment. |
| [Reddit: agent-to-agent payments](https://www.reddit.com/r/AgentsOfAI/comments/1ynp47o/agenttoagent_payments_when_does_x402_make_sense/), 18 Dec 2026 | Cheap, machine-checkable calls can settle instantly; subjective work needs review, strict workflow caps, and output verification. | Make immediate settlement the default and treat review/hold as an explicit policy, rather than making escrow the whole product. |
| [Emma Cui on X](https://x.com/emmacui/status/2133061037603860675), 16 Dec 2026 | Spend limits are siloed across cards, banks, and on-chain rails. | Define a rail-neutral policy counter; the MVP can include a signed/mock off-chain spend adapter while Stellar settlement is real. |
| [Concordium on X](https://x.com/Concordium/status/2129584752118337828), 6 Dec 2026 | Multi-agent systems need accountability without doxxing, using verifiable credentials and ZK privacy. | A provider should see proof of authorization and policy compliance without seeing the user's private context. |
| [Circle on X](https://x.com/circle/status/2128924580857389445), 4 Dec 2026; [Base on X](https://x.com/base/status/2131373400274690519) | x402 is becoming a real per-request API pattern, with thousands of endpoints and operator-set budgets/logs. | The opportunity is the trust and accounting layer around x402/MPP, not another paywall. |

## Saturation check

The current Full Orbit build list contains several spend-policy wallets (PayLeash, Apogee, Bridle), x402/MPP middleware (Orbit402), agent registries/reputation (Lodestar), invoice/reconciliation tools (OrbitAgent and OrbitRecon), muxed payment gateways (BellGate), and multiple escrow/dispute products (Pay-Agent, OrbitEscrow, OrbitProof, Agentic Bay, Even). Generic privacy wallets, RWA guards, prediction markets, and cross-chain treasury agents are also represented.

That rules out a plain daily-budget wallet, a paywall, a registry, a marketplace, a generic escrow, or a privacy wallet as the main idea. Those primitives can still be components of a sharper workflow.

## Proposed project: **MandateRail — a prompt-injection-resistant liability firewall**

**One sentence:** MandateRail is a Stellar-native purchase-order and liability layer for AI agents. It lets an agent buy a paid API or data service only when the call carries a human-approved, expiring mandate and a verifiable provenance receipt; prompt-injection or invoice tampering becomes an on-chain policy failure, and the buyer receives an invoice-ready audit trail without exposing the underlying prompt or financial history.

This is a different perspective because the product starts with the buyer's accounts-payable and liability problem. The wallet is an implementation detail. The user is a company operating agents that buy APIs, data, or compute; the supplier is an x402/MPP service provider.

### Core objects

- **Mandate:** principal smart account, agent/session key, approved provider IDs, asset, total budget, per-call cap, rolling-window cap, purpose hash, policy revision, expiry, and nonce.
- **Capability:** a one-time, recipient-bound authorization derived from the mandate. It cannot be replayed, redirected, or used after expiry.
- **Provenance receipt:** provider signature over mandate ID, request hash, endpoint/version, price, output hash, timestamp, and result status. Raw prompts, secrets, and balances remain off-chain.
- **Policy counter:** optional signed spend summaries from card/bank adapters can reduce the remaining company budget before a Stellar call is authorized. The hackathon demo can use a deterministic mock adapter; real settlement and enforcement happen on Stellar.

### User flow

1. A passkey or multisig owner creates a `PolicyVault` and signs a mandate for a named agent and a small testnet balance.
2. The agent calls an x402 or MPP endpoint with the mandate ID. The provider returns a signed receipt containing the request and output hashes.
3. Soroban `__check_auth` verifies the delegated session key, provider, purpose, nonce, expiry, rolling limits, and receipt signature. A SAC `approve`/`transfer_from` or MPP session settles the call.
4. The contract emits an event containing the mandate ID, policy revision, request hash, output hash, and settlement ID. An auditor can verify the chain of custody without seeing the source text.
5. A dashboard exports an invoice-ready JSON/CSV grouped by agent, provider, purpose, and mandate. A revoke button invalidates remaining capabilities.
6. If the receipt is missing or the request is outside policy, the call is rejected or marked `needs_review`; a high-risk policy can require a human-signed, build-only XDR before settlement. A subjective escrow/refund path is optional, not the core product.

### Four-minute demo

1. A deterministic “FX quote” API costs 0.02 test USDC. The call succeeds and the UI shows the mandate, provenance, and Stellar transaction.
2. The agent receives untrusted text that tries to redirect payment to another provider. The contract rejects the wrong recipient and explains the policy failure.
3. A repeated call exceeds the rolling cap or reuses a nonce. The transaction is rejected on-chain.
4. The owner revokes the agent session. The next call fails even though the agent still holds its key.
5. The auditor opens a receipt link and exports the invoice. The provider can verify that the buyer authorized the call without learning the buyer's private prompt or balance.

### Why Stellar is essential

- Soroban custom accounts and `__check_auth` can enforce stateful rolling limits over the complete authorization context.
- Protocol 27 delegated authentication separates a human root key from short-lived agent session keys.
- SAC allowances and `transfer_from` provide time-bounded, revocable settlement; MPP supports per-request charges and prepaid sessions.
- Soroban events and `queryEvents` make receipt and invoice reconciliation inspectable.
- Composable authorization entries can combine human consent, agent capability, and provider attestation.
- Muxed contract addresses can give each mandate or department a clean accounting address without deploying a new contract per user.
- Protocol 30 Bell is the target environment; a post-quantum ML-DSA signer can be a stretch goal after the core flow works.

### Build scope for the deadline

1. Implement a small Rust `PolicyVault` with typed mandate/capability/receipt structs, `__check_auth`, nonce consumption, expiry, recipient checks, rolling counters, revocation, and events.
2. Add a TypeScript agent middleware that signs the mandate ID and calls one deterministic x402/MPP-compatible test service.
3. Add a provider signer and a dashboard timeline plus invoice export.
4. Deploy to testnet and include contract IDs, transaction hashes, a one-command demo, and tests for success, wrong recipient, over-cap, replay, expiry, and revocation.
5. Keep ZK selective disclosure and real card/bank adapters as clearly labeled stretch work. The MVP can use signed commitments and a mock off-chain spend summary; do not claim a live bank integration.

### Judging fit

| Criterion | Evidence to show |
|---|---|
| Working product (30) | Live testnet contract; successful payment; on-chain rejection traces; revocation; reproducible README and command. |
| Innovation (25) | A proof-carrying payment mandate that binds human consent, agent identity, provider, purpose, and provenance. The novelty is the liability/accounting layer, not another wallet or paywall. |
| Market fit (25) | AI API/data/compute providers and enterprise agent operators need capped procurement, invoice reconciliation, and proof that a call was authorized. Pricing can be per organization or per settled call. |
| Code quality (20) | Small modular Soroban contracts, explicit errors, deterministic tests, typed receipts, clean separation between policy, settlement, provider adapter, and UI. |

### Risks and honest limits

The hackathon resources warn that the smart-account client kits are not publicly audited, so the demo should stay on testnet with small values. A signed provenance hash is not proof that an AI output is correct; it proves who authorized the call and what result the provider claimed. The README should say this plainly. Full ZK proofs, card/bank integrations, and subjective quality disputes are stretch goals; the judging demo should depend only on the deterministic policy and receipt path.

