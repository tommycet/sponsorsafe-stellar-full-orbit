import asyncio
import sys
from pathlib import Path

import httpx


async def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
    spec = Path("docs/superpowers/specs/2026-12-25-sponsorsafe-design.md").read_text(encoding="utf-8")
    system = "Use your own hackathon/competition and Stellar security skills. Browse/search the internet before deciding, citing direct sources and dates. If a source cannot be verified, label it. Be skeptical and distinguish confirmed protocol facts from assumptions."
    user = f"""FINAL ADVERSARIAL DESIGN REVIEW. Read the supplied SponsorSafe spec, but debate it in light of these fresh verified Browser findings:

1. The official Stellar sponsored-reserves guide says sponsors can revoke existing sponsored ledger entries, sponsorship changes update numSponsoring/numSponsored, and minimum balance is (2 + numSubEntries + numSponsoring - numSponsored) * baseReserve. It demonstrates sponsor-only revocation of a sponsored trustline, though the delegate-spending guide has measured LowReserve on attempts to revoke sponsorship of a zero-XLM agent account/trustline.
2. The official Account Merge result-code page says a source account cannot merge while it has non-signer subentries; signers are removed automatically; a source account with numSponsoring > 0 cannot merge; merely being sponsored by another account is NOT a blocker.
3. Official delegate-spending guide says a zero-XLM agent needs sponsored reserves and sponsor fee-bumps; refusing the next fee-bump is the immediate control of that sponsor path; other fee sources may still wrap a valid signed inner tx. Agent signs its own payment and sponsored trustline operations.
4. Browser found [SignerReach Reserve](https://github.com/signerreach/reserve), a current TypeScript pure-function preflight tool for signer-change reserve/fee plans with Testnet evidence; it explicitly excludes trustlines, sponsorship operations, fee bumps and Soroban fees. It creates adjacent competition, so do not call generic reserve preflight novel.
5. Exact names “OrbitMeter” were not verified; Browser results instead show Orbit Spend Guard and a project named Stellar Agent Guard. Do not repeat unverified project-name claims.
6. Judges score working product 30, innovation 25, market fit 25, code quality 20. Private Dora build list is unavailable. The broad idea has no operator interviews or market metrics yet.

Question: What should the v1 actually be: (A) an agent kill-switch, (B) cooperative sponsored-account decommission/closeout compiler, or (C) something else? Debate authority and operation ordering. In particular decide whether an exit path should use sponsor RevokeSponsorship and top-up, or clear/transfer trustline assets then accountMerge while the account is merely sponsored, and what evidence must testnet prove. Do not assume these are interchangeable.

Then score the best version using the four rubric weights, identify the true unique wedge versus SignerReach Reserve/ReserveOps/Cavos/agent policy projects, state exactly what the product can and cannot guarantee, say whether it is winnable and startup-credible, and give an exact revised one-sentence product plus a 60-second judge demo. Cite direct primary sources. Max 700 words.

SPEC:\n{spec}"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={"model": "muse-spark-1.3-contributor", "stream": False, "temperature": 0.5,
                  "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]},
            timeout=240,
        )
    data = response.json()
    answer = data.get("choices", [{}])[0].get("message", {}).get("content", data)
    Path("muse_final_synthesis.txt").write_text(str(answer), encoding="utf-8")
    print(f"HTTP {response.status_code}\n{answer}")


if __name__ == "__main__":
    asyncio.run(main())
