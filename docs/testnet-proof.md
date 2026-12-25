# SponsorSafe testnet proof

Status: **not yet passed**.

The repository currently contains a deterministic, secret-free offline spike. Its
printed hashes and ledger number are fixture values and must not be presented as
public Stellar transaction evidence. The live gate remains open until a disposable
Protocol 30 testnet run produces a public transaction hash and fresh reads proving:

1. the inner transaction is `Payment? -> ChangeTrust(0) -> AccountMerge`;
2. all operation sources are absent and the sponsor signs only the outer fee bump;
3. the transaction result and metadata show the exact USDC payment and actual fee;
4. the agent account is absent after inclusion; and
5. the sponsor's `numSponsoring` decreases by the expected three entries.

Run the offline harness with:

```text
cargo test
cargo run --bin sponsorsafe-spike -- --offline
```

The ignored live test accepts only a sanitized JSON file containing public
evidence:

```text
$env:SPONSORSAFE_LIVE_PROOF = "testnet-secrets/live-proof.json"
cargo test --test testnet_closeout -- --ignored
```

No private key, signed outer envelope, or local secret belongs in this file or in
Git. If the exact closeout cannot be built and submitted through supported tools,
the product claim must be narrowed before UI work proceeds.

