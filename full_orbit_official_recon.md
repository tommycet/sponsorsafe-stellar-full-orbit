# Stellar Hacks: Full Orbit — official page recon

Research method: direct read of the four official DoraHacks pages on 2026-12-26 through the OpenAI Browser tab. This file records the page text that changes product strategy; it is not a substitute for the linked primary Stellar documentation.

## Event dossier

| Item | Official detail | SponsorSafe implication |
|---|---|---|
| Event | Stellar Hacks: Full Orbit; “The 2026 Year in Review Hackathon” | The project must visibly use something Stellar shipped or made practical in 2026. |
| Theme | “No required theme, no required tech.” Build anything on Stellar. | There is no required track to chase; distinctiveness and execution matter more than matching a prompt. |
| Platform | Stellar Soroban | A classic-account tool is eligible because the page says anything on Stellar, but it must explain why classic sponsorship is load-bearing. |
| Tags | Blockchain, Soroban, Rust, DeFi, Payments, Stablecoins, AI Agents, ZK | SponsorSafe fits Payments, Stablecoins, Rust, and AI Agents through the treasury-adapter use case. |
| Format | Virtual | The repository, README, hashes, and short demo need to stand alone for remote judges. |
| Prize pool | $10,000 total, paid in XLM | First $3,000; second $2,000; third $1,250; fourth $1,000; fifth $750; sixth–tenth $400 each. Prizes are per project. |
| Page clock | Page displayed pre-registration 2026-12-10 21:00 UTC+5, submission 2026-12-14 21:00, deadline 2026-12-30 01:00 UTC+5 | The rules say the DoraHacks countdown is official. Recheck the live countdown before submission; do not use the older planning date in isolation. |
| Submission | Public GitHub, GitLab, or Bitbucket repo; full source; clear README; something running on Stellar testnet or mainnet; contract IDs or transaction hashes; clear run instructions or live link. Demo video optional. | SponsorSafe’s testnet hash, one command, and README are mandatory evidence, not polish. |
| Judge behavior | Judges clone, build, run, and check on-chain references. “Anything the judges can’t confirm counts as not done.” Ties go to higher Working Product. | A fixture-only flow cannot receive full Working Product credit. Every claim needs a public hash, reproducible command, or explicit “simulated” label. |

## Details page: what organizers emphasize

The opening story says Stellar shipped six protocol upgrades in 2026; real-world assets grew from about $785 million to more than $5 billion; monthly payment volume rose from $1.8 billion in January to $18.5 billion in October. It names zero-knowledge proofs, smart-account delegation, agent payments, new stablecoins, three cross-chain rails, and a larger toolbox. The copy repeatedly frames the event as a year-in-review build using what is new now.

The page’s submission requirements are intentionally light but concrete: open source, a working Stellar artifact, and clear run instructions. It explicitly prefers an honest unfinished or mocked project to a polished mystery. The judging questions are Working Product (30), Innovation (25), Market Fit (25), and Code Quality (20).

The page links the official rules and community support: Stellar Hacks Telegram (`https://t.me/+xbR70co9lYU1YmQx`) and Stellar Dev Discord (`https://discord.gg/stellardev`). It warns that staff will never DM first for keys, seed phrases, or payment.

## Resources page: current stack signposts

The resources page says to build against **Protocol 30 “Bell”**: mainnet and testnet are on Protocol 30; it lists Stellar CLI 30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0, and Node 22.12 or later. SponsorSafe should pin and record the actual installed versions in the README instead of relying on the older planning date.

The six named upgrades are:

- Protocol 25 “X-Ray”: BN254 and Poseidon host functions for ZK verification.
- Protocol 26 “Yardstick”: contracts can create trustlines and accounts, precise TTL control, and more BN254 math.
- Protocol 27 “Zipper”: delegated authentication for smart accounts, with a delegate-auth example.
- Protocol 28 “Adapter”: faster ledgers, one-update fleet upgrades, and sparse maps.
- Protocol 30 “Bell”: muxed contract addresses, ML-DSA post-quantum signature verification, and millisecond timestamps.

Other resource clusters are smart accounts and passkeys; x402, MPP, and the Stellar CLI for agents; USDT0, Circle CCTP, LayerZero, and Axelar; price oracles; Blend, Soroswap, DeFindex, Aquarius, Curve, AXIS, Zenex, Templar, and XOXNO; Stellar CLI, Scaffold Stellar, OpenZeppelin Contracts, Stellar Registry, RPC `queryEvents`, and fuzzing/property testing; Stellar Raven MCP and Stellar Skills; Stellar Wallets Kit and Varial.

The page’s cautions matter: smart-account kits are not publicly audited, so demos should stay on testnet or small value; cross-chain assets may be mainnet-only or testnet-enabled depending on the rail; allowlists and clawback flags must be checked; never trust a single oracle for money-moving logic; privacy apps are mostly testnet previews; and the ecosystem DB is provided specifically to find existing work before building from scratch.

SponsorSafe’s current plan uses classic sponsored reserves and Protocol 30 testnet evidence, but it does not use Bell, Zipper, or the newer smart-account stack directly. That is eligible, but it leaves a visible “newness” gap. The lowest-risk fix is to make Protocol 30 compatibility explicit and use the current CLI/RPC versions; adding a speculative ML-DSA or Soroban contract feature would increase failure risk and dilute the closeout story.

## Ideas page: official prompts and crowding signal

The official prompts are directions, not requirements:

- Mild: oracle median/staleness price guard; Circle CCTP deposit from any chain; passkey smart account with sponsored transactions; x402 endpoint settled in EURC or USDT0; Stellar Registry reproducible-build verification.
- Medium: agent wallet with daily budget and approved merchants; CLI checkout for x402/MPP; borrow against tokenized assets or exit them through Blend, Templar, Curve, or AXIS; x402/MPP payment dashboard; yield router across vaults and lending pools.
- Spicy: ML-DSA quantum-safe account; Confidential Tokens wallet; Protocol 28 fleet upgrade factory; muxed contract-address deposit system.
- Wild: prediction/options/collateral-backed stablecoin market; per-token or per-second MPP micropayments; cross-chain treasury agent using CCTP, LayerZero, and Axelar under human policy.

The page explicitly says these showed up repeatedly: shielded pools and mixers, x402 paywalls, agent registries and marketplaces, ZK KYC gates, proof-of-reserves demos, and Battleship or poker clones. SponsorSafe is not one of those named repeated categories. Its risk is different: judges may see it as a generic operational dashboard unless the live sponsored-account closeout, exact authorization boundary, and reserve-entry delta are undeniable.

The page gives a strategic warning that supports the current narrow scope: a sharp, working mild project beats an unfinished moonshot.

## Rules page: eligibility and disqualification audit

The rules were last updated December 9, 2026. Submissions open December 14 and close on the deadline shown by DoraHacks; late submissions are not accepted. Eligibility requires age 18+, no listed sanctions or restricted-region conflicts, legal ability to receive cryptocurrency, no SDF/organizer/judge or immediate-family conflict, and no employer or other-agreement conflict. The organizer may request eligibility information.

Entry requires DoraHacks registration and a BUIDL submitted before the deadline. Only work done during the submission period is scored; the repository at the deadline is what judges score. The work must be original or use third-party code/assets/services under valid licenses; no malware, exposed secrets/private keys, infringement, or unlawful/harmful behavior. Each project can win only one prize.

Judges may reject unconfirmable claims, fake or borrowed on-chain evidence, hidden or misleading content, or use of several accounts to manipulate judging. The decisions are final. If fewer than ten eligible submissions meet the requirements, unawarded prize slots may remain unawarded.

Prize verification requires one named payee, Didit identity verification with government ID and live selfie, sanctions/PEP screening, possible device/location checks, team eligibility confirmation, a controlled Stellar address and tax forms when requested, within 14 days of notice. Submissions are public and not confidential. SDF and the organizer receive a non-exclusive license to show and promote the submission; similar ideas may be developed independently.

## Decision impact

SponsorSafe remains eligible and outside the page’s explicitly repeated categories, but it is not automatically a strong entry. The official judge behavior raises the working-product bar: the plan must produce a real Protocol 30 testnet transaction hash, public source, one-command run path, and an honest README. The resources page also makes it clear that a classic-account build needs a deliberate explanation for why it uses the stable, narrow primitive instead of the event’s newer smart-account/agent-payment prompts.

The go/no-go condition is therefore stricter than “the architecture is sound”: proceed to development only if a disposable Protocol 30 testnet fixture can complete the cooperative Payment → ChangeTrust(0) → AccountMerge flow, with the sponsor fee-bump, source-account disappearance, destination asset delta, and sponsor sponsorship-count change all independently readable from public chain data. If that spike fails, SponsorSafe should be reframed as a signed closeout compiler/preflight tool or replaced before UI and durability work.
