# Stellar Hacks: Full Orbit — competition-skill recon and demo gate

> **Superseded decision:** this recon contains the earlier AnchorCheck direction and stale clock. The final selected concept is SponsorSafe Cooperative Closeout. Read [final_idea_verdict.md](final_idea_verdict.md), [judge_story_and_pitch.md](judge_story_and_pitch.md), and [the final design spec](docs/superpowers/specs/2026-12-25-sponsorsafe-design.md). Event and research facts below remain historical context; re-check dates before submission.

Prepared 25 December 2026 after installing `hackathon-skill` globally as the `competition` skill. Sources are the official DoraHacks detail, resources, ideas, and rules pages plus the Browser research already saved in this workspace.

## Phase 0 event dossier

| Field | Verified finding | Build consequence |
|---|---|---|
| Event | Stellar Hacks: Full Orbit, sponsored by Stellar Development Foundation and hosted on DoraHacks | Use Stellar as the load-bearing platform and submit through DoraHacks |
| Event window | Pre-registration: 10 Dec 2026 16:00 UTC; submissions: 14 Dec 2026 16:00 UTC to 29 Dec 2026 20:00 UTC | At 25 Dec 2026 10:29 UTC, about **105 hours 30 minutes** remain |
| Format | Online event; judges clone, build, run, and inspect on-chain references | README and reproducible run command are as important as the video |
| Rubric | Working product 30, Innovation 25, Market fit 25, Code quality 20 | Prioritize one reliable end-to-end flow and verifiable evidence |
| Tracks | DoraHacks reports one **Default Track** and no additional track descriptions | There is no track-arbitrage advantage; optimize for the main rubric |
| Bounties | DoraHacks reports `bountiesCount: 0` | Do not invent sponsor bounties or add decorative integrations |
| Prize pool | $10,000 total: $3,000 / $2,000 / $1,250 / $1,000 / $750 / $400 for places six through ten | A complete submission has more expected value than an ambitious unfinished one |
| Required artifact | Public source repository, something running on Stellar testnet or mainnet, contract IDs or transaction hashes, and clear run instructions or a live link; video optional | Put the contract ID and transaction hash above the fold in the README |
| Eligibility | Participant must meet age, sanctions, location, legal, and organizer/judge conflict rules | Self-check eligibility before registration; do not put restricted users or funds in the demo |
| New-code rule | Only work done during the submission period is scored; the repository at the deadline is judged | Start a fresh code repository now and commit continuously |
| Integrity rule | Judges cannot credit claims they cannot confirm; fake or borrowed on-chain evidence can disqualify the project | Use real testnet references, label fixtures/mocks, and disclose prior concept research |
| Judges | Names are not listed on the public page; rules say they clone, build, run, and check on-chain references | Optimize for a cold-start judge who has not seen the pitch |

Organizer language to keep in the pitch:

- “Build against Protocol 30.”
- “Mainnet and testnet both run Protocol 30 ‘Bell’.”
- “A sharp, working ‘mild’ project beats an unfinished moonshot.”
- “Claims the judges can’t confirm count as not done.”
- The submission requires “a public source code repository,” something on testnet/mainnet with “contract IDs or transaction hashes,” and “clear run instructions or a live link.”

## DQ audit

The current workspace is **not a Git repository** and contains research markdown only. There are no pre-existing code commits to submit and no in-window code history to misrepresent. This is clean for a new implementation, provided the implementation starts in a new repository after the 14 December submission opening.

If the project is later moved into another repository, run the competition skill's oldest/newest commit and in-window commit checks before submission. Disclose the existing research and concept documents in the README; disclose prior research rather than presenting it as code built during the event.

## Phase 0.75 research finding

### Past winners — data

HackMeridian and Istanbul winners repeatedly shipped a narrow workflow with a visible transaction: Alloy's fund operations, TroqPay's private B2B yield payments, BookerBob's proof of loyalty, Pacta's medical-tourism refund terms, Pera's TRY-to-USDC flow, Koul's conditional execution, Plink's escrow links, Mono's anchor reliability score, StellarCard's card limits, and Payper's duplicate-financing guard. Mono is the closest validation for AnchorCheck; it is also the reason the build must add route action, signed evidence, and CI rather than copy a score dashboard.

### VC and user signals — data plus inference

a16z Frontier and Circle emphasize programmable machine money, deterministic settlement, attribution, and standards. Sequoia's Inference essay emphasizes risk tiers, evidence, deterministic tools, abstention, logs, and recovery. Insight's essays emphasize data-layer bottlenecks, systems of action, boring mission-critical workflows, and measurable service outcomes. Hacker News and social discussion reject unattended agent spending without provenance and recovery. **Inference:** the strongest product is a verifiable operational service, not another autonomous wallet.

### Current Stellar stack — data

The resources page says mainnet and testnet run Protocol 30 Bell with CLI 30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0, and Node 22.12+. The current stack includes Protocol 27 delegated auth, Protocol 28 fleet upgrades and sparse maps, Protocol 30 muxed contract addresses, ML-DSA verification, and millisecond timestamps; x402, MPP, agent CLI, passkeys, sponsored fees, CCTP, LayerZero, Axelar, oracle providers, confidential tokens, and ZK verifiers are also listed.

**AnchorCheck use:** its evidence schema uses Protocol 30 millisecond timestamps and its Soroban `HealthRegistry` is the durable, inspectable route record. x402/MPP facilitator health can be a later adapter. Do not make every listed primitive a dependency.

### Improvement proposals / upgrade guides — data

The official resources link the six 2026 upgrades: [Protocol 25 X-Ray](https://stellar.org/blog/developers/stellar-x-ray-protocol-25-upgrade-guide), [Protocol 26 Yardstick](https://stellar.org/blog/foundation-news/stellar-yardstick-protocol-26-upgrade-guide), [Protocol 27 Zipper](https://stellar.org/blog/foundation-news/stellar-zipper-protocol-27-upgrade-guide), [Protocol 28 Adapter](https://stellar.org/blog/developers/adapter-protocol-28-upgrade-guide), and [Protocol 30 Bell](https://stellar.org/blog/developers/bell-protocol-30-upgrade-guide). AnchorCheck should be built and tested against Bell, not an older Soroban SDK. It does not need a speculative proposal feature to score well.

## Phase 1 — decision

### Pick: AnchorCheck / StellarRoute Health

**One sentence:** a wallet or agent asks, “Which Stellar payout route is usable right now?” AnchorCheck answers with a fresh, signed, on-chain-verifiable health result and a deterministic fallback.

The accepted trade-off is scope: support one or two anchors deeply and make the evidence/route loop excellent. Do not attempt a global provider network, real KYC automation, a full payment switch, or every SEP in the first version.

Runner-up: ZeroXLM, a sponsored-agent lifecycle control plane. It has a strong developer pain point, but fee-bump, reserve, revocation, and smart-account integration risk is higher and it sits closer to the crowded agent-wallet category.

### Three-part filter

- **Offline core:** the demo uses recorded SEP responses and deterministic failure fixtures. The route decision, signature verification, registry state, and UI run without a live provider. A real testnet transaction is included as a separately linked proof artifact.
- **Under 30 seconds:** “It proves which Stellar payout route is usable and switches away from a broken one.”
- **Wow inside one minute:** the first route is deliberately made stale; the route API rejects it, shows the signed failure reason, and selects the second route.

### Why the platform is load-bearing

The Soroban `HealthRegistry` stores evidence hashes, expiry, protocol, asset/country pair, publisher, and emits events. The UI links to a Stellar transaction. Protocol 30 timestamps make freshness explicit. A normal database can cache the same data, but it cannot supply the public Stellar-native evidence and transaction trail that the wallet/agent can verify.

## Phase 2 — 90-second demo script

1. **Problem (0–15s):** “Maya runs a Stellar payroll app. An anchor's quote endpoint goes stale after a worker starts a payout, so her app has no trustworthy way to know whether the route is usable.”
2. **Before (15–30s):** Show two routes marked “available” by a simple status flag. The first has an expired quote and a broken transaction poll; a payout would strand the user in a support queue.
3. **Trigger (30–45s):** Maya runs `anchorcheck run`, or clicks **Check routes**. The runner signs the canonical result and publishes its hash/expiry to `HealthRegistry`.
4. **Aha (45–70s):** The first route fails the freshness/issuer check. The API rejects it, displays the reason and evidence hash, and immediately chooses the second route. The Soroban transaction is visible beside the decision.
5. **Close (70–90s):** “AnchorCheck turns an opaque status flag into a verifiable route decision. Wallets, payroll apps, and agents can integrate the API or run it in CI before money moves.” Show the one-command run, contract ID, and testnet transaction link.

## Clock and gates

Assuming work starts at the current 25 December 10:29 UTC:

| Time | Gate | Required artifact |
|---|---|---|
| 25 Dec, now–18:00 UTC | Recon/research | This dossier, the demo script, repository initialized |
| **26 Dec, 13:00 UTC** | **Skeleton by 25% of remaining time** | Local fixture → route decision → UI/API response; no polish |
| 26 Dec, 13:00–29 Dec, 02:00 UTC | Core build | Runner, signature, registry, route fallback, one real testnet proof |
| 29 Dec, 02:00 UTC | Code freeze | Stop adding features; hardcode and rehearse the demo path |
| 29 Dec, 02:00–18:30 UTC | Ship | Polish UI, record video twice, verify README and links |
| **29 Dec, 19:30 UTC** | **Submit** | Submit at least 30 minutes before the 20:00 UTC deadline |

## Versioned scope

**v1 — must demo:** fixture-backed SEP-10/SEP-24 checks for one or two anchors; canonical signed result; stale/issuer/quote failure reasons; Soroban registry; route API; fallback; testnet transaction; CI exit code; README.

**v2 — only if v1 is complete:** SEP-6 adapter, RPC/oracle/asset endpoint checks, public badge, alert webhook, x402/MPP facilitator adapter.

**v3 — mention only:** multi-region provider fleet, uptime SLAs, live KYC flows, bank adapters, and a commercial marketplace.

## Ship and distribution checklist

- README first three lines state the problem, the one-sentence product, and the live/testnet proof.
- Put a screenshot or short GIF above the fold; include a simple architecture diagram.
- Mark every external call as live, recorded, fixture, or mocked.
- Include the contract ID, publish transaction hash, testnet route/payment hash, and one-command run.
- Use a current, calm interface with real health data; avoid a generic gradient/AI-chat UI.
- Post one short failure/fallback clip in the Stellar Hacks Telegram and Stellar Dev Discord, then tag only relevant Stellar/anchor teams.
- Create a small product landing page or domain only if it does not steal time from v1.
- Submit to the Default Track; there are no listed bounties to stack.

## Pre-submission failure check

- One route decision is visible in the first minute.
- Offline demo still works if an anchor, RPC, or third-party service is down.
- The real testnet evidence is verifiable and not borrowed.
- No raw KYC data, private keys, or secrets are committed.
- The README says what is real and what is recorded.
- The project has one coherent workflow rather than five partial features.
- The code can be explained by the builder who submits it.
