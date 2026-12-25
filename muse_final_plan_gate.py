import asyncio
import sys
from pathlib import Path

import httpx


async def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
    spec = Path("docs/superpowers/specs/2026-12-25-sponsorsafe-design.md").read_text(encoding="utf-8")
    plan = Path("docs/superpowers/plans/2026-12-25-sponsorsafe.md").read_text(encoding="utf-8")
    system = (
        "Use your own current Stellar protocol, Rust/XDR, security, and hackathon implementation skills. "
        "Browse primary sources before answering. Be strict and return only remaining blockers or contradictions, "
        "with direct URLs for any correction. Do not praise and do not write code."
    )
    user = f"""FINAL IMPLEMENTATION-PLAN GATE.

The plan now uses one Rust binary, imported agent-signed inner XDR, local sponsor outer signing, exact fee formula `bid >= max((n+1)*B, ceil((n+1)*F/n))`, Horizon fee_stats, absent operation sources, max(low/medium/high) minimal signer sets, finite ledger bounds with pre-submit off-by-one guard, Horizon enumeration plus RPC known-entry cross-check, durable permit states with byte-identical recovery, inner-hash polling and exact outer-envelope own/external classification, retention-aware NOT_FOUND, and a vanilla embedded console. The user wants the implementation plan, tests, verification, and Muse challenge fully settled.

Read the current spec and plan. Return:
1) any remaining factual protocol error;
2) any plan/spec type or state contradiction;
3) any mandatory test missing for the promised demo;
4) one final conditional score and strongest failure mode.
If none, say “No blocker” and list the one live testnet gate that must pass. Max 700 words.

SPEC:\n{spec}\n\nPLAN:\n{plan}"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={
                "model": "muse-spark-1.3-contributor",
                "stream": False,
                "temperature": 0.3,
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
    Path("muse_final_plan_gate.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
