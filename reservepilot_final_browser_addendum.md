# ReservePilot final Browser addendum

> **Historical research only:** this scan remains useful for competitor context, but its ReservePilot recommendation, top-up/revoke demo sequence, and score are superseded by the SponsorSafe decision in [final_idea_verdict.md](final_idea_verdict.md). The latest protocol distinction is that cooperative account decommissioning and sponsor-only graduation are different workflows.

Date: 2026-12-25

## Fresh duplicate scan (Browser)

The required Browser GitHub search for `"sponsored reserve" Stellar` returned four repositories. Two are a close product overlap:

- [Plinger/reserveops-web](https://github.com/Plinger/reserveops-web) — a Next.js dashboard for inspecting Stellar sponsored-reserve commitments. Its README says it accepts a public testnet sponsor address and displays sponsored accounts, trustlines, signers, XLM reserve requirements, and coverage gaps.
- [Plinger/reserveops-api](https://github.com/Plinger/reserveops-api) — a read-only testnet API that itemizes sponsored accounts, ordinary trustlines, and additional signers and compares those entries with the sponsor's Horizon total.

Both repositories' READMEs explicitly state that they do not decide whether sponsorship can be revoked or prepare transactions. The repositories show four and three commits respectively, dated 27 September 2026, and have zero stars. They still occupy the inventory/liability-dashboard wedge, so ReservePilot must not pitch that as its novel contribution.

A Browser search for `"LowReserve" Stellar revoke` returned zero repositories. A search for `"sponsored reserve" revoke Stellar` also returned zero repositories. A search for `Stellar sponsored agent pause fee-bump` returned zero repositories. These results support a narrower distinction around lifecycle control, but they do not prove there are no private DoraHacks submissions.

## Decision impact

ReservePilot's broad inventory/calculator version is no longer a 91/100 idea. A realistic estimate is 84–86/100:

| Criterion | Broad ReservePilot | Narrow SponsorSafe lifecycle guard |
|---|---:|---:|
| Working product /30 | 25 | 27 |
| Innovation /25 | 19–21 | 22–23 |
| Market fit /25 | 23 | 23–24 |
| Code quality /20 | 17 | 17 |
| **Total /100** | **84–86** | **89–91** |

The lock decision is therefore conditional: build only the narrow **SponsorSafe** wedge (working name), described as “safe stop and safe closeout for zero-XLM sponsored agents.” The visible demo is:

1. an agent at 0 XLM signs a USDC payment;
2. the treasury fee-bumps it;
3. clicking **Pause** refuses the next fee-bump immediately;
4. **Revoke dry run** explains the exact `LowReserve` blocker;
5. the tool emits a deterministic top-up → empty trustline → revoke → merge XDR recipe and shows a before/after sponsor liability.

Drop a generic reserve dashboard, multi-agent monitoring, x402 marketplace, and broad wallet features from v1. ReserveOps can be mentioned in the competitive section as adjacent read-only inventory, while SponsorSafe owns the lifecycle safety action.

## Official event context (Browser)

The DoraHacks ideas page currently shows 1,080 builds and 1,978 hackers, and repeats the organizer guidance that a “sharp, working ‘mild’ project beats an unfinished moonshot.” Its idea list includes “Agent wallet with real limits” and “No seed phrase, no fees,” making a generic agent wallet or sponsored-transaction demo crowded. SponsorSafe's differentiator is operational recovery and revocation safety.
