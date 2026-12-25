import asyncio
import sys
from pathlib import Path
import httpx


async def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
    prompt = """Use your own current Stellar and hackathon skills. Browse official primary sources before answering, especially:
https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail
https://dorahacks.io/hackathon/stellar-hacks-full-orbit/resources
https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas
https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules

Be adversarial and cite direct URLs. Full Orbit says it is open theme, requires a public repo/full README, something running on Stellar testnet or mainnet with contract IDs or transaction hashes, and clear run instructions; judges clone/build/run, unconfirmable claims count as not done, only in-window work scores, ties favor Working Product. Resources emphasize Protocol 30 Bell, smart accounts, x402/MPP, cross-chain, ZK, oracles, DeFi, developer tooling, and AI assistance. Ideas explicitly say repeated categories include shielded pools/mixers, x402 paywalls, agent registries/marketplaces, ZK KYC, proof-of-reserves, and Battleship/poker.

SponsorSafe: one Rust binary for one sponsored classic G account, one sponsored USDC trustline, zero XLM. It gates ordinary fee-bumps through its own treasury adapter, then admits one exact closeout when the agent cooperates. Inner signed by agent: Payment? -> ChangeTrust(0) -> AccountMerge. Sponsor signs outer fee-bump. It binds exact XDR, absent operation sources, thresholds, fee formula, ledger bounds, and snapshot. It persists permits across crashes and emits a provider-attested consistency bundle from result/meta plus fresh reads.

Return only:
1. Any remaining protocol or rules blocker.
2. Whether it is genuinely distinct from the repeated categories or likely to look generic.
3. Whether adding a Protocol 30 / smart-account feature helps or hurts.
4. A conservative 30/25/25/20 score and hard decision: proceed, revise, or replace.
5. The exact first live acceptance test and kill condition.
Max 900 words. Do not write code."""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={"model":"muse-spark-1.3","stream":False,"temperature":0.25,"messages":[{"role":"user","content":prompt}]},
            timeout=300,
        )
    Path("muse_full_orbit_go_no_go.status").write_text(str(response.status_code), encoding="utf-8")
    response.raise_for_status()
    data = response.json()
    answer = data.get("choices", [{}])[0].get("message", {}).get("content", data)
    Path("muse_full_orbit_go_no_go.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except Exception as exc:
        Path("muse_full_orbit_go_no_go.error").write_text(repr(exc), encoding="utf-8")
        raise
