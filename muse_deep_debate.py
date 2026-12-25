import asyncio
import json
import sys
from pathlib import Path

import httpx


BASE_URL = "http://127.0.0.1:18610"
KEY = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text(encoding="utf-8").strip()
SPEC_PATH = Path("docs/superpowers/specs/2026-12-25-sponsorsafe-design.md")
SPEC = SPEC_PATH.read_text(encoding="utf-8")
CONTEXT = """This is a serious Full Orbit project decision. Judge rubric: working product 30, innovation 25, market fit 25, code quality 20. Submission needs public repo, run instructions, testnet/mainnet proof and verifiable transaction hashes. Ideas field is crowded in generic agent wallets, x402/MPP, sponsorship onboarding, escrow and payment dashboards. Adjacent public projects: ReserveOps Web/API are read-only sponsored reserve inventory and say they do not decide revocability or prepare transactions; Cavos Reserve is reserve/fee payment, not closeout. Official Stellar docs: zero-XLM agents need sponsored reserves plus fee-bumped transactions; sponsorship revocation may fail LowReserve; refusal to fee-bump is only the immediate stop on the sponsor's controlled relayer path. This product does not claim to block other fee sources. Startup ambition: open-source deterministic safety core first, hosted control plane later; first ICP agent facilitators/operators that sponsor many accounts and own fee-bump path. Debate the specification as written, not an imagined broader product. Use the internet and your own research/competition skills if available. Cite concrete URLs/dates. Clearly label unverifiable claims; do not invent citations."""

ROLES = [
    (
        "Full Orbit judge / competition strategist",
        "Apply your hackathon-winning/competition skill and web-research skill. Read the official DoraHacks Full Orbit detail, resources, and ideas pages; compare relevant recent winners/builds and current Stellar primitives. Debate judge legibility, exact rubric fit, novelty after competition overlap, scope, and the one-minute demo. Score all 4 criteria separately and explain evidence. Recommend minimum changes and likely judge question.",
    ),
    (
        "Stellar protocol engineer / security reviewer",
        "Apply your Stellar protocol, secure-systems and code-review skills. Browse current official Stellar documentation/specifications (CAPs, sponsored reserves, fee-bumps, account merge, agent guidance) and cite sources. Challenge every transaction, reserve, signer, pause, XDR, concurrency and recovery assumption. Give concrete required invariants and dangerous false claims. Decide if the design is actually enforceable and testable.",
    ),
    (
        "startup founder / seed investor",
        "Apply your startup, customer discovery and product strategy skills; research comparable infra products and credible user pain online with citations. Debate best ICP, buying trigger, wedge, defensibility, OSS/SaaS split, pricing, market validation and expansion. Distinguish a hackathon demo from a venture-scale company. Give a 90-day post-hackathon validation plan and measurable go/no-go thresholds.",
    ),
    (
        "hostile demo director / competing team",
        "Apply your demo-story, judge psychology and competitive research skills. Browse current Full Orbit project listings/public repos and identify overlap or unsupported uniqueness. Attack the story, UX, proof claims and technical demo path. Design a tightly timed 60-90 second demo, identify the first visible wow, one likely failure, exact proof artifact, and what to cut. Cite sources.",
    ),
]


async def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    results = []
    async with httpx.AsyncClient() as client:
        for role, task in ROLES:
            messages = [
                {
                    "role": "system",
                    "content": "You are an independent expert. Use your own skills and browse/search the internet as requested. Be critical, evidence-based, and concrete. If browsing is unavailable, say so before making claims. Do not defer to other reviewers.",
                },
                {"role": "user", "content": f"ROLE: {role}\n\nREVIEW TASK: {task}\n\nHACKATHON CONTEXT: {CONTEXT}\n\nSPECIFICATION TO DEBATE:\n{SPEC}\n\nReturn 350-600 words with: verdict, evidence/citations, strongest disagreement with the spec, must-change items, cuts, test/proof requirements, and hackathon winability assessment."},
            ]
            try:
                response = await client.post(
                    f"{BASE_URL}/v1/chat/completions",
                    headers={"Authorization": f"Bearer {KEY}"},
                    json={"model": "muse-spark-1.3-contributor", "stream": False, "temperature": 0.65, "messages": messages},
                    timeout=240,
                )
                data = response.json()
                review = data.get("choices", [{}])[0].get("message", {}).get("content", data)
                record = {"role": role, "status": response.status_code, "review": review}
            except Exception as exc:
                record = {"role": role, "status": "exception", "review": str(exc)}
            results.append(record)
            print(f"\n===== {role} [{record['status']}] =====\n{review}\n", flush=True)
            Path("muse_deep_debate_results.json").write_text(json.dumps(results, indent=2, ensure_ascii=True), encoding="utf-8")


if __name__ == "__main__":
    asyncio.run(main())
