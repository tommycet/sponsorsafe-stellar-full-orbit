# SponsorSafe

SponsorSafe is a narrow Stellar treasury-control experiment. With agent
cooperation, the intended product will land one exact sponsored-account
closeout (`Payment? -> ChangeTrust(0) -> AccountMerge`) and reconcile public
transaction evidence with the sponsor's reserve-entry change. Its pause
boundary applies only to the treasury adapter it owns.

## Current status

The pushed `sponsorsafe/task1-spike` branch contains the first secret-free,
offline vertical slice. It validates closeout shape, operation ordering,
implicit operation sources, finite ledger bounds, positive USDC syntax, the
fee-bump minimum formula, and the evidence schema. It does **not** sign or
submit Stellar transactions, and it does not contain Stellar XDR yet.

The live Protocol 30 testnet gate is therefore **not passed**. The hashes and
ledger number printed by the offline command are fixture values. They are not
public chain evidence.

## Run the verified offline slice

```text
cargo test --offline
cargo run --bin sponsorsafe-spike -- --offline
```

The `--live` flag exits intentionally until a supported Stellar SDK/CLI path,
disposable credentials, and a documented fixture are available. The ignored
test accepts only a sanitized proof file and is not a substitute for obtaining
the public transaction itself:

```text
$env:SPONSORSAFE_LIVE_PROOF = "testnet-secrets/live-proof.json"
cargo test --test testnet_closeout -- --ignored
```

## Hard acceptance gate

Before adding UI or claiming a working product, the implementation must produce
one public Protocol 30 testnet closeout with:

- an agent-signed inner transaction and sponsor-only outer fee-bump signature;
- exact `Payment? -> ChangeTrust(0) -> AccountMerge` order and absent operation
  sources;
- included result/meta showing the exact USDC payment and actual fee;
- fresh reads showing the agent account is absent; and
- sponsor `numSponsoring` reduced by exactly three, with the reserve delta
  reconciled from the included ledger evidence.

If that cooperative closeout cannot land through supported tools, the product
claim must be narrowed or stopped. A local fixture cannot pass this gate.

