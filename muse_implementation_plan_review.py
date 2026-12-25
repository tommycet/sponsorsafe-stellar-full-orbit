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
        "Use your own Stellar protocol, Rust/XDR engineering, security, testing, and hackathon skills. "
        "Browse/search current internet sources before answering, prioritizing official Stellar docs, "
        "Rust SDK/XDR references, RPC/Horizon APIs, and relevant source code. Cite direct URLs and dates. "
        "Be adversarial: identify implementation contradictions, impossible tests, scope traps, and claims "
        "that require live testnet evidence. Do not invent APIs."
    )
    user = f"""DEBATE THE IMPLEMENTATION PLAN, THEN RECOMMEND THE BEST BUILD ORDER.

Product: SponsorSafe. It supports one sponsored classic G account with one sponsored USDC trustline and exactly zero native XLM. Ordinary requests through its treasury fee-bump adapter are denied after pause. One exact CloseoutPermit can pass while paused: an agent-high-threshold-signed inner transaction performs Payment of the bound USDC balance (if nonzero), ChangeTrust(0), AccountMerge to one approved destination. The sponsor separately signs the outer fee-bump. The permit binds full network/passphrase, agent, asset/issuer/destination, snapshot/policy/plan hashes, inner hash, operation sources, inner fee, outer fee bid/cap, unsigned outer payload hash, sequence, and PreconditionsV2 ledger bounds. A durable write-ahead permit store allows only byte-identical recovery. Unknown submission resolves via inner and outer hashes and labels a third-party fee-bump external. Proof uses included envelope/result/meta plus fresh final reads. UI is a static page served by one Rust listener. No code has started.

Review the supplied spec and current plan. Debate:
1. Is the Rust module boundary and single-port architecture the smallest reliable implementation? Propose exact crate/module boundaries and which planned abstractions to cut.
2. Is the task order correct? Identify the first vertical slice that should be built and the hard go/no-go testnet gate before UI.
3. Challenge the Stellar transaction/XDR implementation details: fee-bump minimum fee and inner per-operation fee, signatures/thresholds, PreconditionsV2 ledger bounds, account merge, ChangeTrust(0), operation source accounts, transaction result/meta retrieval, and third-party wrappers. Cite primary docs.
4. Design a meaningful test pyramid with exact unit, golden XDR, fake-adapter, crash/restart, property/table, integration, and testnet tests. Which tests are mandatory for the hackathon and which should be cut? Give named cases and assertions; no vague “test edge cases.”
5. Challenge permit durability and idempotency: states, atomic persistence, lock, crash points, unknown outcome, duplicate submit, replay, and external wrapper. Recommend exact state transitions.
6. Challenge proof verification: what must be stored, what must be fetched, how to attribute Payment and sponsorship changes, and what cannot be proven offline.
7. Score implementation feasibility against the Full Orbit rubric and remaining clock. Recommend a cut list if a solo developer has about 74 hours. State the strongest failure mode.

Return:
- a short verdict (best architecture/order or a correction);
- an ordered implementation plan with 6–10 tasks, each with files, interfaces, tests, and a pass/fail gate;
- mandatory test matrix;
- exact testnet acceptance checklist;
- what to cut;
- conditional score and winability.

Max 1400 words. Do not write code. Do not accept a claim merely because it appears in the supplied plan.

SPEC:\n{spec}\n\nCURRENT PLAN:\n{plan}"""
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
    Path("muse_implementation_plan_review.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
