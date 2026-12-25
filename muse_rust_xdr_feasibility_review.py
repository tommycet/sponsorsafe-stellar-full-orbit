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
        "Use your own Stellar protocol engineering, Rust/XDR, RPC/Horizon, security, and test-design skills. "
        "Browse current internet sources before answering, prioritizing official Stellar docs, stellar-xdr "
        "source/XDR definitions, RPC/Horizon references, and SDK repositories. Cite direct URLs and dates. "
        "Be skeptical: distinguish facts from likely-but-unproven assumptions and do not invent crate APIs."
    )
    user = f"""DEEP FEASIBILITY AUDIT OF THE REVISED SPONSORSAFE IMPLEMENTATION PLAN.

The revised plan deliberately uses one Rust binary, embedded static HTML, one concrete Horizon/RPC adapter, imported agent-signed inner XDR, local sponsor outer signing, durable permit states, and a hard testnet spike before UI. It supports one zero-XLM classic account, one sponsored USDC trustline, and one approved destination. Closeout is Payment? -> ChangeTrust(0) -> AccountMerge in one inner transaction wrapped by a sponsor fee-bump.

Audit every protocol and engineering detail in the supplied spec and plan:
1. Is the claimed fee formula correct for classic inner transactions and fee-bump envelopes, and how should code derive it from network base fee without hard-coding? Identify exact operation counts and minimum checks.
2. Are operation source accounts, signature thresholds, extra signatures, PreconditionsV2 ledger bounds, sequence, memo/extensions, muxed addresses, and fee-bump envelope bindings specified correctly?
3. Can Horizon enumerate the required classic account subentries and sponsorship relationships, and what can Stellar RPC getLedgerEntries actually prove or not prove? Identify a practical completeness invariant for this narrow fixture.
4. Is the Payment -> ChangeTrust(0) -> AccountMerge sequence valid for zero-XLM sponsored account with USDC? List exact failure/result codes and preconditions worth testing. Challenge any unsupported native-balance/account-merge wording.
5. Does polling by inner hash and inspecting the outer envelope correctly distinguish SponsorSafe-paid inclusion from a third-party fee-bump? What are unknown/NOT_FOUND/retention semantics to encode?
6. Is the durable permit state machine safe across crash points and duplicate submits? Identify any flaw in the proposed states or persistence ordering.
7. Review the mandatory tests and propose the smallest exact test matrix that still earns code-quality/security credibility in a hackathon. Identify tests that are too ambitious.
8. Give exact corrections to the plan, a final go/no-go verdict, conditional rubric score, and strongest remaining failure mode. Max 1200 words. Do not write code.

SPEC:\n{spec}\n\nPLAN:\n{plan}"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={
                "model": "muse-spark-1.3-contributor",
                "stream": False,
                "temperature": 0.4,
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
    Path("muse_rust_xdr_feasibility_review.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
