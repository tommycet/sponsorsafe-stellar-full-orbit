import asyncio
from pathlib import Path
import httpx


async def main():
    key = Path(r"C:\Users\Pata nahi\Documents\bot-testing\muse2api\data\api_key").read_text().strip()
    prompt = """FINAL SHORT GATE. Audit this implementation summary for any remaining Stellar protocol contradiction. Return 'No blocker' or concrete corrections only.

One Rust binary; imported agent-signed inner XDR; local sponsor signs outer fee-bump. One zero-XLM classic G account, one sponsored USDC trustline, one destination distinct from agent/sponsor. Inner Payment? -> ChangeTrust(0) -> AccountMerge. Operation sources absent. Sequence=agent+1. PreconditionsV2 ledgerBounds only; inclusion min<=L<max and submit only while current<max-1. Inner fee F; n operations; Horizon fee_stats base B; outer bid >= max((n+1)B, ceil((n+1)F/n)) and <= cap. Agent minimal signatures meet max(low,medium,high); sponsor meets low. Horizon enumerates account/subentries/offers/data/signers/claimable balances; RPC known entries cross-checks but cannot enumerate. Canonical fixture: numSponsoring=0, subentry_count=1, numSponsored=3, one ordinary USDC trustline, no extras. Pause denies ordinary requests; one exact CloseoutPermit passes once. Permit states prepared/reserved/signed/dispatching_unknown/included_own/included_external/included_failed/validation_failed/expired. Store is locked/fsynced; signed outer bytes recovered byte-identically. Poll inner hash, inspect actual outer; own only exact reserved outer hash; NOT_FOUND stays unknown until maxLedger plus retention. Proof attributes payment/sponsor changes from result/meta and fresh final reads; calls artifact consistency bundle. Return score and one live gate."""
    async with httpx.AsyncClient() as c:
        r = await c.post("http://127.0.0.1:18610/v1/chat/completions", headers={"Authorization": f"Bearer {key}"}, json={"model":"muse-spark-1.3-contributor","stream":False,"temperature":0.2,"messages":[{"role":"user","content":prompt}]}, timeout=180)
    print(r.status_code)
    print(r.text)
    if r.status_code == 200:
        data=r.json(); ans=data.get("choices", [{}])[0].get("message",{}).get("content",data)
        Path("muse_final_plan_gate_short.txt").write_text(str(ans), encoding="utf-8")


asyncio.run(main())
