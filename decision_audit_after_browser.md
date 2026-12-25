# Competition-skill decision audit — AnchorCheck versus ReservePilot

> **Superseded:** this audit predates the Muse protocol debate and contains a now-invalid closeout flow and 89/100 estimate. The final choice is SponsorSafe Cooperative Closeout; use [final_idea_verdict.md](final_idea_verdict.md) and [the updated spec](docs/superpowers/specs/2026-12-25-sponsorsafe-design.md).

> **Final update:** a later Browser scan found [ReserveOps Web](https://github.com/Plinger/reserveops-web) and its [API](https://github.com/Plinger/reserveops-api), which already cover read-only sponsored-reserve inventory. The build recommendation is therefore narrowed to **ReservePilot Closeout / Agent Sponsorship Circuit Breaker**: immediate fee-bump pause, machine-checkable revoke dry-run, `LowReserve` recovery plan, and testnet closeout proof. See [final_idea_verdict.md](final_idea_verdict.md) for the final 89/100 score.

Research pass: 25 December 2026, using the tagged OpenAI Browser runtime and the installed `competition` skill. This audit updates the earlier recommendation after checking public GitHub repositories and the live Full Orbit pages.

## Verdict

**AnchorCheck is no longer the best idea. Do not build it as previously specified.** The core concept is already represented by several public projects:

- [anchor-tools/stellar-anchor-doctor](https://github.com/anchor-tools/stellar-anchor-doctor) — live diagnostic scanner covering SEP-1, SEP-10, SEP-24, SEP-38, SEP-6, TLS, and CORS;
- [anchorcheck-labs/anchorcheck](https://github.com/anchorcheck-labs/anchorcheck) — read-only SEP-24 discovery, info, transaction checks, local good/bad mocks, and JSON reports;
- [AnchorSentry-model/sep-test-suite](https://github.com/AnchorSentry-model/sep-test-suite) — automated SEP compliance test runner;
- [thequeenofweb3/x402-stellar](https://github.com/thequeenofweb3/x402-stellar) — x402 conformance suite, failover gateway, and batch settlement;
- the recent Istanbul winner **Mono** — live SEP-6/SEP-10/SEP-24 reliability scores.

Adding a Soroban evidence registry and route fallback improves AnchorCheck, but a judge can reasonably call it a better packaged version of an existing category. Its revised estimated score is **81/100**, with innovation as the weak point.

## New pick: ReservePilot

**ReservePilot is an operations console and CLI for sponsored zero-XLM Stellar agents.** It provisions a G-account and USDC trustline with sponsored reserves, tracks the sponsor's reserve liability, fee-bumps an asset payment, and explains whether a pause, revoke, or account close is actually safe.

The product's central insight is that **revoking sponsorship is not the same as stopping an agent**. The official Stellar agent guide says a zero-XLM agent must be created with sponsored reserves, given an asset or allowance, and fee-bumped by the treasury. It also documents that revoking sponsorship from an account with no XLM fails with `LowReserve`. ReservePilot makes that lifecycle visible and gives the operator a safe recovery path.

### Why this survives the uniqueness check

The public Full Orbit build page currently reports 1,078 builds but keeps the list private. A public GitHub search for the exact hackathon phrase found 207 repositories. The visible set is heavily concentrated in agent wallets, x402/MPP, escrow, invoices, splits, QR payments, privacy, claimable balances, and Protocol 30 vaults. Keyword counts in the 207 public repositories were approximately:

| Theme | Public repositories |
|---|---:|
| agent | 77 |
| payment | 65 |
| escrow | 48 |
| x402 | 27 |
| invoice | 19 |
| wallet | 16 |
| claimable balance | 14 |
| passkey | 7 |
| anchor | 5 |
| sponsor | 2 |
| reserve | 0 |

These counts are a public-repository signal, not a complete count of the private DoraHacks list. They show a strong crowding pattern and a much thinner public field for sponsored-reserve operations.

The closest existing work is useful context but not a duplicate:

- [stellar-sponsored-agent-account](https://github.com/oceans404/stellar-sponsored-agent-account) provides an onboarding API that creates a sponsored account and USDC trustline. It does not provide a sponsor liability ledger, fee-bump budget, revoke preflight, or safe closeout workflow.
- [KryptWarden](https://github.com/martins-ngene/kryptwarden) is a sophisticated policy wallet and zero-XLM x402 relayer. It keeps an agent key at zero XLM, but its main product is spending policy and approval holds, not the classic G-account sponsored-reserve lifecycle or sponsor accounting.
- Current Full Orbit repositories include generic sponsored-pay and passkey projects, but the public exact-phrase scan found no dedicated sponsored-reserve audit/revocation product.

This makes ReservePilot a narrower and more defensible wedge than a new wallet. The uniqueness claim remains an inference until the organizers reveal the private build list; ask in the Stellar Hacks Telegram/Discord before locking the name.

## Direct ecosystem evidence

The Browser-read [Stellar sponsored-reserves guide](https://developers.stellar.org/docs/build/guides/transactions/sponsored-reserves) says:

- sponsored reserves cover account creation, trustlines, offers, signers, data entries, and claimable balances;
- they do not cover transaction fees or smart-contract storage;
- sponsorship uses a begin/operation/end sandwich signed by both accounts;
- the sponsor's liability is reflected in `numSponsoring`, while the sponsored account reports `numSponsored`;
- a new account can be created with a zero starting balance;
- the sponsor can revoke or transfer a sponsorship, but the beneficiary must still satisfy minimum-balance rules.

The Browser-read [fee-sponsorship guide](https://developers.stellar.org/docs/build/guides/transactions/fee-sponsorship) distinguishes fee-bumps, sponsored reserves, and relayers. A fee-bump pays the fee of a transaction an agent already signed; it does not provide reserves. Sponsored reserves currently accumulate base-reserve liability on the sponsor, and relayers cover resource fees/rent for contract accounts.

The Browser-read [delegate-spending guide](https://developers.stellar.org/docs/tools/cli/agent-cli/guides/delegate-spending) gives the exact operational failure mode: a zero-XLM agent cannot pay its own fee; the treasury must fee-bump each transaction. Attempting to revoke sponsorship while the agent still has no XLM fails with `LowReserve`. The guide explicitly says not to use sponsorship revocation as the kill switch; declining to sign the next fee-bump is the immediate control.

## ReservePilot MVP

1. **Snapshot and calculator.** Import a sanitized Horizon/RPC account snapshot. Show `numSponsoring`, `numSponsored`, trustlines, signers, XLM balance, estimated reserve exposure, and fee-bump spend. Provide deterministic JSON output.
2. **Provision flow.** Create a testnet zero-XLM agent account and a sponsored USDC trustline using the three-operation sponsorship sandwich. Display the account and trustline reserve liability.
3. **Fee-bump payment.** The agent signs a small USDC payment. The sponsor wraps it in a fee-bump, submits it, and the UI shows inner source, fee source, fee charged, and transaction hash.
4. **Safe-stop controls.** `pause` marks the agent as stopped and refuses to fee-bump new transactions immediately. `revoke --dry-run` simulates account/trustline sponsorship removal and explains every blocker.
5. **Closeout recipe.** If `LowReserve` would occur, ReservePilot produces the minimal sequence: top up the agent's reserve, empty the asset trustline, revoke the trustline/account sponsorship, and merge the account when no subentries remain. Every step is shown as an unsigned XDR or testnet transaction.
6. **Offline demo mode.** Recorded account snapshots and transaction results reproduce the calculator and error explanation without a live network. The submission separately links the real testnet provisioning, fee-bump, and closeout transactions.

## 90-second demo gate

1. **Problem:** “A wallet provider has 500 zero-XLM agents. It knows the agents' USDC spend, but not how much XLM reserve liability it owns or whether it can revoke an agent safely.”
2. **Before:** Show a dashboard with an agent at 0 XLM and a sponsor carrying account and trustline reserves. A naive revoke returns `LowReserve`.
3. **Trigger:** Click **Pause agent**. ReservePilot stops future fee-bumps immediately, without pretending the reserve has been revoked.
4. **Aha:** Click **Revoke dry run**. The tool explains the exact reserve blocker, creates a top-up/empty/revoke/merge plan, and shows the predicted reserve recovery.
5. **Proof:** Run the plan on testnet. The agent signs a USDC payment, the treasury fee-bumps it, then the sponsor safely closes the sponsorship. Show the two transaction hashes and the before/after liability.
6. **Close:** “ReservePilot turns scattered Stellar sponsorship rules into an operator control plane. Wallets and agent runtimes can onboard zero-XLM users without losing track of reserves or confusing pause with revoke.”

## Skill filter

- **Offline core:** the calculator, preflight logic, and demo fixtures work without a live provider. Testnet is a proof artifact, not a runtime dependency for the wow moment.
- **Under 30 seconds:** “It tells a sponsor how much reserve it owns and whether an agent can be revoked safely.”
- **Wow in one minute:** the agent has 0 XLM, a fee-bumped payment still succeeds, and a naive revoke fails with an explained `LowReserve` path.
- **N=1:** one sponsor and one agent are enough; no marketplace or network effect is required.
- **Platform load-bearing:** CAP-33 sponsored reserves, fee-bumps, trustline subentries, and Stellar account merge semantics are the product, not decoration.

## Scorecard

| Candidate | Working /30 | Innovation /25 | Market /25 | Code /20 | Total | Decision |
|---|---:|---:|---:|---:|---:|---|
| **ReservePilot** | 27 | 23 | 24 | 17 | **91** | **Build** |
| AnchorCheck after public-competition scan | 26 | 15 | 22 | 18 | 81 | Drop as the main project |
| FundOps / tokenized-fund administration | 22 | 20 | 21 | 16 | 79 | Alloy and multiple RWA/dividend projects reduce edge |
| MandateRail / agent purchase firewall | 21 | 15 | 20 | 16 | 72 | Too many current Full Orbit policy-wallet and escrow entries |

The main risk is technical: the sponsorship sandwich and fee-bump signing are easy to get subtly wrong. That is acceptable because the project can keep v1 to one account, one trustline, one asset payment, and one safe closeout. The README must state that the closeout recipe is testnet-only and unaudited.

## Clock and scope

Keep the earlier competition-skill clock: local skeleton by **26 December 13:00 UTC**, code freeze around **29 December 02:00 UTC**, and submission by **29 December 19:30 UTC**. The skeleton is three local fixtures: `snapshot.json` → reserve exposure table → `LowReserve` preflight explanation.

Do not add an x402 marketplace, a general-purpose smart wallet, a multi-agent policy engine, or a global monitoring network. Those are already crowded and would destroy the one-minute demo.
