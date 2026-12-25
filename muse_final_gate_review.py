import asyncio
import sys
from pathlib import Path

import httpx


async def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
    spec = Path("docs/superpowers/specs/2026-12-25-sponsorsafe-design.md").read_text(encoding="utf-8")
    verdict = Path("final_idea_verdict.md").read_text(encoding="utf-8")
    system = (
        "Use your own Stellar protocol/security and hackathon judging skills. Browse/search current "
        "internet sources before answering, prioritizing direct official Stellar docs and protocol/XDR "
        "references. Cite direct URLs. Be adversarial, separate verified facts from inference, and "
        "identify any claim that still needs testnet evidence."
    )
    user = f"""FINAL GATE REVIEW of SponsorSafe's revised v1.

New behavior: while paused, ordinary requests through the SponsorSafe treasury adapter are denied. The only exception is an unused, separately acknowledged one-shot CloseoutPermit, bound to a high-threshold agent-signed inner XDR, exact plan/destination, fee bid and cap, unsigned outer fee-bump payload hash, sequence and finite PreconditionsV2.ledgerBounds. The adapter consumes the permit before sponsor signing; an unknown submit outcome can only resolve the same tx hash; altered/replayed/expired requests remain denied. The closeout order is USDC Payment if nonzero -> ChangeTrust(0) -> AccountMerge, one inner transaction. The agent signs the inner XDR, the sponsor signs/pays the outer fee-bump. The single destination receives both USDC and any merged XLM. V1 operator acknowledgment is local and explicitly non-cryptographic.

Read the full revised spec and verdict below. Challenge specifically: (1) whether this one-shot exception is internally safe and leaves the ordinary pause claim honest; (2) any missing transaction/XDR/fee-bump authority or replay condition; (3) whether payment-result metadata plus fresh final reads proves the promised outcome; (4) whether the scope is feasible and judge-clear under the remaining hackathon clock; (5) weighted 30/25/25/20 score and honest winnability. Do not simply praise. Return only remaining blockers, precise wording fixes, primary-source URLs and required testnet proof. Max 800 words.

SPEC:\n{spec}\n\nVERDICT:\n{verdict}"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={
                "model": "muse-spark-1.3-contributor",
                "stream": False,
                "temperature": 0.45,
                "messages": [
                    {"role": "system", "content": system},
                    {"role": "user", "content": user},
                ],
            },
            timeout=300,
        )
    response.raise_for_status()
    data = response.json()
    answer = data.get("choices", [{}])[0].get("message", {}).get("content", data)
    Path("muse_final_gate_review.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
