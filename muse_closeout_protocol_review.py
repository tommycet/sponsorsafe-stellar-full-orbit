import asyncio
import sys
from pathlib import Path

import httpx


async def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    key_path = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key")
    key = key_path.read_text(encoding="utf-8").strip()
    spec = Path("docs/superpowers/specs/2026-12-25-sponsorsafe-design.md").read_text(encoding="utf-8")
    system = (
        "Use your own Stellar protocol/security, hackathon judging, and product skills. "
        "Before answering, browse/search current internet sources, prioritizing official Stellar docs, "
        "SEP/protocol specs, and source code. Cite direct URLs and page dates. Separate verified fact, "
        "inference, and testnet-only assumption. Challenge the proposal rather than agreeing."
    )
    user = f"""INDEPENDENT FOLLOW-UP DEBATE: SponsorSafe v1 protocol and hackathon specification.

The prior four Muse perspectives were judge strategist (69/100), Stellar security (66/100), startup/product (68/100), and hostile demo (68/100). Final synthesis recommended a cooperative sponsored-account decommission compiler rather than calling this a global kill-switch.

Challenge this candidate cooperative path:
  one agent-signed inner transaction, treasury fee-bumped:
  1) Payment of the exact USDC balance to an explicitly approved destination that already has the issuer trustline;
  2) ChangeTrust(limit=0) for the now-empty agent trustline;
  3) AccountMerge to an explicitly approved destination.

Claimed rationale: account merge is blocked by non-signer subentries; signers are automatically removed; an account merely being sponsored by someone else does not block merge; the source account cannot merge while it sponsors others. No top-up and no RevokeSponsorship in this cooperative route. Sponsor-only graduation/detach would instead atomically top up the beneficiary to its post-revoke minimum and revoke sponsor-owned sponsorship, leaving the account alive. Pause only declines new fee-bumps from SponsorSafe's own treasury path.

Do not take those claims on trust. Research and debate all of these:
1. Can a Stellar classic transaction apply a trustline payment, then ChangeTrust(0), then AccountMerge atomically, with a fee-bump outer transaction? What exact signer/threshold, sequence, fee-source, destination-trustline, reserve, and operation-order constraints apply? Does merging release account sponsorship automatically? Is there a subtle AccountMerge restriction on an account whose account entry is sponsored?
2. Does same-transaction execution prevent a temporary LowReserve state, and is zero XLM plus a fee-bump enough for every operation here? What happens if any op fails?
3. What exact blocker inventory must a deterministic compiler inspect (offers, data, trustlines, signers, claimable balances, sponsorship relationships, liquidity pools, clawback/issuer auth, smart-contract context, etc.)? Which conditions are impossible to infer from a simple account snapshot?
4. What is the correct safe behavior when the agent key is missing, compromised, or refuses cooperation? Distinguish stopping this sponsor's path from global containment and reserve recovery. Is the “cooperative” product still meaningful/winnable?
5. Evaluate whether the second top-up+RevokeSponsorship graduation path belongs in hackathon v1 or should be excluded to reduce risk. Challenge market fit and demo clarity. Give weighted scores from working product 30, innovation 25, market fit 25, code quality 20. Be conservative about unvalidated demand.
6. Cite direct current primary sources and identify the exact testnet proof required before this specification can make each claim. Say explicitly if a claim cannot be established from docs alone.

Finish with: (a) corrected product sentence, (b) a 60-second judge demo, (c) a must-have vs cut list for v1, and (d) your confidence and strongest reason this might lose. Max 1100 words.

SPEC FOR CONTEXT:\n{spec}"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            "http://127.0.0.1:18610/v1/chat/completions",
            headers={"Authorization": f"Bearer {key}"},
            json={
                "model": "muse-spark-1.3-contributor",
                "stream": False,
                "temperature": 0.55,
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
    Path("muse_closeout_protocol_review.txt").write_text(str(answer), encoding="utf-8")
    print(answer)


if __name__ == "__main__":
    asyncio.run(main())
