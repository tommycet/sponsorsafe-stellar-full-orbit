# Stellar Hacks: Full Orbit — Browser research and recommended project

> **Superseded recommendation:** this file records the earlier AnchorCheck idea. After the public duplicate scan, Muse debates, and protocol correction, the selected concept is SponsorSafe Cooperative Closeout. See [final_idea_verdict.md](final_idea_verdict.md) and [the current spec](docs/superpowers/specs/2026-12-25-sponsorsafe-design.md).

Research date: 25 December 2026. I used the tagged OpenAI Browser runtime for the public pages below. The goal was to find a product that is small enough to ship before the deadline, distinct from the visible Full Orbit crowd, and useful to Stellar developers and businesses.

## Recommendation

Build **AnchorCheck (StellarRoute Health)**: an open, machine-readable reliability and conformance layer for Stellar anchors and payout routes.

An anchor operator or wallet runs a small test suite against an SEP-6/SEP-24/SEP-10 service. AnchorCheck checks authentication, supported assets, quotes, fees, transaction creation, polling, settlement state, amount and issuer consistency, latency, and stale responses. It signs the canonical result, publishes its hash and expiry to a small Soroban registry, and exposes an API that wallets, payroll products, remittance apps, and agents can use to select a fresh route. If the preferred route is degraded, the demo automatically falls back to another route and explains the failed check.

This is deliberately more than a score page. The useful product is the **test runner + signed evidence + route decision**. A wallet or agent can make a deterministic decision from the evidence instead of trusting an undocumented “anchor available” flag.

### Why this is the best wedge

- Anchor integration failures are a concrete Stellar ecosystem problem. SEP-10, SEP-6, SEP-24, asset issuers, quotes, KYC states, and asynchronous transaction polling must all agree before a payment can complete.
- The recent Istanbul winner **Mono** validates demand for live anchor testing. AnchorCheck should differentiate by being continuous, open, CI-friendly, signed, and usable as a route-selection API across anchors, RPCs, oracle feeds, and asset metadata.
- The current Full Orbit crowd already contains many generic agent wallets, spend-cap products, paywalls, registries, escrow tools, invoice tools, and privacy wallets. AnchorCheck uses agentic payments only as a consumer of reliable routes.
- It is feasible in a few days: most of the value is a deterministic TypeScript runner and a small Soroban registry, with one real testnet flow plus repeatable fixtures for failures.

## MVP that can be demonstrated

1. **Runner/CLI.** `anchorcheck run --anchor <url> --protocol sep24` executes the supported SEP checks. For the deadline, support one or two anchors deeply: SEP-10 authentication, SEP-24 info/fee/quote, a withdrawal simulation, and transaction polling. It records response time, HTTP/API errors, auth failures, quote expiry, fee mismatch, asset/issuer mismatch, transaction status transitions, and stale data. SEP-6 checks are added when the anchor exposes them.
2. **Signed evidence.** The runner emits canonical JSON, a SHA-256 hash, a score with individual reasons, `checked_at`, `expires_at`, and the checker public key. Raw KYC data and secrets never enter the registry.
3. **Soroban registry.** A compact `HealthRegistry` contract stores the latest evidence hash, score, protocol, asset/country pair, publisher, and expiry, and emits an event. The README includes the testnet contract ID and transaction hash.
4. **Route API and dashboard.** `GET /routes?asset=USDC&country=...` returns only fresh results, ranked by a transparent policy. The UI shows the last check, failure reason, freshness, and a link to the evidence and Stellar transaction.
5. **Fallback demo.** The app first selects a healthy route. A fixture or intentionally unavailable endpoint makes the first route fail; the API rejects the stale result and selects the next healthy route. A testnet payment or payment-intent record is then created with the selected route.
6. **CI mode.** A wallet or anchor repository can run the checks in CI and fail a build when a breaking SEP change, issuer mismatch, or stale endpoint is introduced.

The demo should include one real public testnet anchor or endpoint and deterministic fixtures for the remaining failure states. It should never claim that a fixture is a live provider.

## Why Stellar is essential

SEP anchors are a Stellar-specific interoperability surface. Soroban gives the project a neutral, inspectable registry for signed health evidence; events make updates easy for indexers; and low-cost, fast testnet settlement makes the route decision verifiable. The product can later cover x402/MPP facilitators, RPCs, oracle feeds, and token metadata using the same evidence format.

## Four-minute demo script

1. Register two anchor routes and show their supported asset/country pair.
2. Run the SEP checks. One route receives a fresh green result and a Soroban registry transaction; the other receives a red result because its quote or transaction polling is stale.
3. Ask the route API for `USDC → country`. It returns the healthy route, the score breakdown, the evidence hash, and the expiry time.
4. Make the first route unavailable. The same request selects the second route and shows the reason for the switch.
5. Open the evidence link, verify the signature/hash, and show the on-chain event and testnet transaction.
6. Run `anchorcheck ci` with a deliberately mismatched issuer. The command exits non-zero with a useful explanation.

## Research findings

### Hackathon requirements and crowding

The [DoraHacks detail page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail) lists a $10,000 XLM pool and scores working product (30), innovation (25), market fit (25), and code quality (20). The [resources page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/resources) targets Protocol 30 Bell, Stellar CLI 30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0, and Node 22.12+. It calls out smart-account delegation, passkeys, MPP/x402, SAC allowances, tokenized assets, privacy, cross-chain rails, and oracles. The [ideas page](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas) already names daily-budget agent wallets, agent payment dashboards, cross-chain treasury agents, and similar common directions.

The public build scan shows repeated entries in these categories:

- spend-policy wallets: PayLeash, Apogee, Bridle, Halyard;
- x402/MPP middleware and registries: Orbit402, Lodestar, OrbitPay, Agentic Bay;
- escrow, proof, and disputes: Pay-Agent, OrbitEscrow, OrbitProof, Even;
- invoices and reconciliation: OrbitAgent, OrbitRecon, BellGate;
- privacy wallets, RWA guards, and cross-chain treasury products.

That makes a plain agent wallet, paywall, registry, escrow, or privacy wallet a weak choice. A product can still consume those primitives inside a specific operational workflow.

### What recent winners teach

The [StellarLight hackathon archive](https://stellarlight.xyz/hackathons) lists HackMeridian 2026, Stellar Pro Hackathon Istanbul 2026, Real-World ZK, Agents, Scaffold, and Build Better.

**HackMeridian 2026** ([winner page](https://stellarlight.xyz/hackathons/hackmeridian-2026)) recognized:

- Nest, for discovery/research and wallet-approved DeFi execution;
- Alloy on Stellar, for multi-asset fund tokens with pricing, rebalancing, redemption, and a live mainnet product;
- ZKross;
- TroqPay Private Yield, for private B2B payments over DeFindex vault shares;
- BookerBob: Proof of Loyalty, for a ZK proof of customer in agentic commerce;
- 4ward.

Other visible HackMeridian builds included Blendlord (yield-bearing rental deposits), Writz Protocol (native BTC lending without a bridge or custodian), Witness (proof-before-payment), UsagePay (metered machine-to-machine payments), Tsuna (AI-proposed DeFi vaults with on-chain limits), Stellar-Split, Pactlane, Sozu Offline, Sendr Pay, and stablecoin-close. The pattern is a concrete workflow with a live transaction, rather than a broad protocol claim.

**Stellar Pro Hackathon Istanbul 2026** ([winner page](https://stellarlight.xyz/hackathons/stellar-pro-hackathon-istanbul-2026)) recognized:

- Pacta, medical-tourism escrow with cancellation/refund terms and Turkish-lira payout;
- Pera Wallet, TRY anchor to USDC, DeFindex idle funds, and agent spending caps;
- Koul, a keeper-triggered conditional execution engine;
- Plink, crowdfunding links backed by Soroban escrow;
- Mono, live SEP-6/SEP-24/SEP-10 anchor reliability scores;
- StellarCard, Stripe virtual cards linked to Stellar contracts with per-transaction limits;
- Payper, invoice financing with on-chain ETTN hashes to prevent duplicate financing.

The lesson is encouraging for AnchorCheck: **Mono shows the pain is real**, while the product should add continuous evidence, a public registry, CI integration, and an actual route decision so it is not only another score dashboard.

The [DoraHacks Build Better recap](https://dorahacks.io/blog/events/stellar-25-recap/) also shows the same pattern: PayZoll_Stellar won with global payroll and automated token swaps; StellarFinance built an advisor/client workflow with verification, reputation, escrow, and portfolios; and Soroban-to-MCP plus Policy Signers shipped a practical developer tool. Useful, narrow products beat abstract infrastructure demos when the workflow is visible.

### VC, partner essays, and Substacks

These sources were used as product signals, not as proof that a hackathon idea will receive funding.

| Source | Observed signal | Consequence for the build |
|---|---|---|
| [a16z Frontier: 8 big ideas](https://a16zfrontier.substack.com/p/8-big-ideas-for-2026-and-more-trends) | Stablecoins upgrade existing ledgers; RWA value is in origination, credit, compliance, and standards; agents need attribution and nanopayments; privacy is a moat. | Build an evidence and settlement standard that plugs into existing workflows, not another exchange. |
| [a16z Frontier: Money for machines](https://a16zfrontier.substack.com/p/money-for-machines-circle-ceo-jeremy) | AI agents may become primary stablecoin users; real-money systems need deterministic settlement, identity, interoperability, and operating standards. | A route must be machine-readable, fresh, signed, and deterministic. |
| [a16z: Stripe and the APIs of the future](https://a16z.com/stripe-the-apis-of-the-future) | Agents are API customers; metering, fraud control, routing, and programmable payments are the hard infrastructure. | Expose a clean API and route decision rather than only a dashboard. |
| [Sequoia Inference: The Inevitable Hallucination](https://inferencebysequoia.substack.com/p/the-inevitable-hallucination-a-founders) | Reliable AI products need risk tiers, evidence trails, deterministic tools, abstention, logs, policy, and recovery. | Return a reason and evidence for every health decision; fail closed on stale data. |
| [Sequoia AI Ascent 2026](https://www.sequoiacap.com/article/ai-ascent-2026) | The agent stack is models, tools, and harnesses; founders should build from the customer back. | AnchorCheck is a tool/harness for a real payout workflow, not a model wrapper. |
| [Insight 2026 predictions](https://www.insightpartners.com/ideas/2026-investor-predictions/) | The data layer is a bottleneck; systems of action and boring mission-critical workflows matter; agents need dynamic identity and credentials. | Treat health evidence as a data layer that makes a payment system act safely. |
| [Insight: Eight trends for 2027](https://insightpartners.com/ideas/predictions-2027/) | AI's next market is services and outcomes; finance, tax, and accounting are attractive because results can be evaluated; trust is layered and CFOs want predictable outcome pricing. | A check with a pass/fail reason, timestamp, and evidence hash is an evaluable service outcome. |
| [Insight on Stuut](https://www.insightpartners.com/ideas/behind-the-investment-stuut-technologies/) | AI-native accounts receivable wins by delivering invoices, matching payments, handling disputes, and posting back to ERPs. | The valuable product is operational execution and reconciliation, not a static analytics page. |
| [Insight raising-capital guide](https://insightpartners.com/ideas/raising-capital) | Usage, retention, cost, and measurable operating improvement are more persuasive than a large TAM. | Demo freshness, failed checks caught, route fallback, and settlement cost. |
| [Founders Fund portfolio](https://foundersfund.com/portfolio/) | Public portfolio evidence clusters around hard outcomes such as payments, industrial systems, and developer infrastructure. | Choose a hard operational outcome. |
| [Tiger Global](https://www.tigerglobal.com/) and [PIP 17 coverage](https://hedgefundalpha.com/news/tiger-global-pip-17-investor-letter/) | Tiger publishes little current technical thesis material; public evidence points to concentrated, research-driven bets and exposure to AI/search, vertical software, and cross-border fintech. | Treat this as portfolio evidence, not an official Tiger claim; solve an expensive workflow with a narrow product. |

### Hacker News and social discussion

- [Ask HN: Is there a real need for agentic transactions?](https://news.ycombinator.com/item?id=50796130): discovery is acceptable, but unattended purchase raises liability, hallucinated spend, coarse merchant categories, and responsibility questions.
- [Personal Finance in Claude](https://news.ycombinator.com/item?id=50754686) and [privacy and AI](https://news.ycombinator.com/item?id=50814983): read-only financial access still exposes sensitive history; users want minimization, sandboxing, and auditable scopes.
- [Versine](https://news.ycombinator.com/item?id=50637120): passkeys, allowlists, and caps help, but model-triggered payments still need provenance.
- [Provably](https://news.ycombinator.com/item?id=50750099): hold-and-verify payments validate demand for conditional settlement, while also showing that generic escrow is crowded.
- [AgentJam](https://news.ycombinator.com/item?id=50891739) and [Me Runtime](https://news.ycombinator.com/item?id=50715867): agent discovery and local payment gatekeepers are active product areas.
- [Emma Cui on X](https://x.com/emmacui/status/2133061037603860675): spending controls are siloed across card, bank, and on-chain rails.
- [Base on X](https://x.com/base/status/2131373400274690519) and [Circle on X](https://x.com/circle/status/2128924580857389445): x402-style pay-per-use endpoints and operator-set limits are becoming visible patterns.
- [Concordium on X](https://x.com/Concordium/status/2129584752118337828): multi-agent collaboration needs identity and accountability without doxxing.
- [Reddit discussion of agent-to-agent payments](https://www.reddit.com/r/AgentsOfAI/comments/1ynp47o/agenttoagent_payments_when_does_x402_make_sense): cheap machine-checkable calls can settle immediately; subjective work needs review, strict limits, and evidence.

The common signal is not “make another autonomous wallet.” It is “make an automated financial action explainable, bounded, and recoverable.” AnchorCheck applies that lesson to the route and service layer.

### Direct Stellar ecosystem evidence

- [Stellar anchor platform SEP guide](https://developers.stellar.org/docs/platforms/anchor-platform/sep-guide/sep24) and the [Anchor Platform issue tracker](https://github.com/stellar/anchor-platform/issues) show that SEP integration is a real software surface with operational failure modes.
- [Fee sponsorship](https://developers.stellar.org/docs/build/guides/transactions/fee-sponsorship) and [sponsored reserves](https://developers.stellar.org/docs/build/guides/transactions/sponsored-reserves) distinguish reserves from fees and contract storage. This is a real developer gap, but a full sponsored-agent control plane is technically riskier for the deadline.
- The [agent CLI guide](https://developers.stellar.org/docs/tools/cli/agent-cli/guides/delegate-spending) explains that a zero-XLM agent needs sponsored reserves, a trustline/allowance, fee-bumped transactions, and careful revocation semantics.
- The [x402 facilitator guide](https://developers.stellar.org/docs/tools/cli/agent-cli/guides/pay-for-apis-x402#facilitators) lists several facilitators with different network coverage and trust/audit status. This is a plausible future adapter for AnchorCheck’s evidence format.
- The ecosystem also has upgrade/security signals such as [CVE-2026-26267](https://securityonline.info/cve-watchtower/cve-2026-26267/) and the Protocol 28 Wasm-hash notice. They support the need for operational monitoring, but a generic upgrade monitor already appears in the Full Orbit crowd.

## Candidate comparison

Scores are estimates against the four judging criteria, out of 100. They include feasibility for the remaining submission window and visible crowding.

| Candidate | Working product /30 | Innovation /25 | Market fit /25 | Code quality /20 | Total | Decision |
|---|---:|---:|---:|---:|---:|---|
| **AnchorCheck: signed health + route fallback** | 28 | 22 | 24 | 18 | **92** | **Build** |
| ZeroXLM: sponsored-agent lifecycle control plane | 23 | 22 | 24 | 16 | 85 | Good second choice; higher Soroban/fee-bump risk and agent-wallet crowding |
| FundOps: tokenized-fund NAV/dividend administration | 22 | 21 | 23 | 16 | 82 | Useful, but Alloy already validates and occupies much of this direction |
| MandateRail: agent purchase mandates and provenance | 22 | 21 | 22 | 16 | 81 | Strong problem, but overlaps many Full Orbit spend-policy and escrow products |
| Generic anchor uptime dashboard | 29 | 14 | 22 | 19 | 84 | Too close to Mono; add signed evidence, CI, and route action or do not build |

## Implementation plan for the deadline

**Day 1 — runner and schema:** define canonical check results, implement SEP-10/SEP-24 checks and fixtures, add issuer/amount/expiry validation, and make the CLI produce signed JSON.

**Day 2 — Stellar registry:** implement and deploy `HealthRegistry` to testnet, publish hashes and expiry, emit events, and write a small query endpoint.

**Day 3 — route action:** build the dashboard, route ranking, stale-result rejection, fallback selection, and one real testnet payment or payment-intent flow.

**Day 4 — proof:** add failure/recovery tests, CI mode, README, contract ID, transaction hashes, a one-command local demo, and a short video showing the fallback.

## Submission checklist

- Public repository with one-command setup and a clear architecture diagram.
- Protocol 30-compatible versions listed in the README.
- Soroban testnet contract ID, publish transaction hash, and at least one route/payment transaction hash.
- Screenshots or video of a successful check, an intentionally failed check, and automatic fallback.
- A table of checks and deterministic scoring rules.
- Explicit statement that health evidence proves observed integration behavior at a time, not the solvency or honesty of an anchor.
- No raw KYC, prompts, private keys, or user financial history in the registry.
- Tests for stale results, mismatched issuer, expired quote, bad signature, unavailable endpoint, and fallback.

The project should be pitched as **“status pages tell you that a service is down; AnchorCheck proves which Stellar route is usable right now and gives the caller a safe fallback.”**
