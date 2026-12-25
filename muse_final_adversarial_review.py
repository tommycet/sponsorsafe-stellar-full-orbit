import asyncio
import sys
from pathlib import Path
import httpx


async def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
    system = (
        "Use your own current Stellar protocol, Rust/XDR, security, testing, and hackathon skills. "
        "Browse current primary sources before answering, prioritizing official Stellar docs and source code. "
        "Be adversarial and concise. Separate facts, assumptions, and testnet-only claims. Do not write code."
    )
    user = """FINAL ADVERSARIAL REVIEW OF A SPONSORSAFE IMPLEMENTATION PLAN.

Product: one Rust binary for one sponsored classic G account with one sponsored USDC trustline and zero XLM. It gates ordinary fee-bumps through its own treasury adapter. After pause, one exact separately acknowledged permit may pass. The agent supplies an agent-signed inner transaction: Payment of the bound USDC balance if nonzero, ChangeTrust(0), AccountMerge to one approved destination. The sponsor signs only the outer fee-bump. The plan uses absent operation sources, sequence=agent+1, PreconditionsV2 ledger bounds, Horizon fee_stats base fee, and outer bid >= max((n+1)*B, ceil((n+1)*F/n)). Agent signatures meet max(low,medium,high); sponsor meets low. Horizon enumerates the account while RPC only cross-checks known entries. A locked fsynced store has states prepared/reserved/signed/dispatching_unknown/included_own/included_external/included_failed/validation_failed/expired. Inclusion is polled by inner hash and own is claimed only for a byte/hash-identical outer envelope. NOT_FOUND remains unknown until maxLedger and retention. A consistency bundle verifies result/meta plus fresh final reads. UI is embedded vanilla HTML on one localhost port. No implementation has started.

Audit only remaining risks:
1. Is there any factual Stellar protocol contradiction in this exact path or fee formula?
2. What is the smallest first vertical slice and hard go/no-go acceptance test? Identify any task-order or scope mistake.
3. Is the permit state machine/persistence ordering complete enough for a hackathon, or is a state/transition/lock rule missing?
4. Is the proof wording honest? Name any statement that must be weakened.
5. Give the three most important mandatory tests and the three cuts that improve win probability.
6. Give a conservative conditional rubric score and the single strongest failure mode.

Return: blocker corrections first; then a compact verdict. Cite direct URLs for corrections. Max 900 words."""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={
                "model": "muse-spark-1.3-contributor",
                "stream": False,
                "temperature": 0.25,
                "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}],
            },
            timeout=300,
        )
    response.raise_for_status()
    data = response.json()
    answer = data.get("choices", [{}])[0].get("message", {}).get("content", data)
    Path("muse_final_adversarial_review.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
