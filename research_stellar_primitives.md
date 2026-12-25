# Stellar primitives for an agentic escrow demo

Sources: [MPP docs](https://developers.stellar.org/docs/build/agentic-payments/mpp), [Agent CLI](https://developers.stellar.org/docs/tools/cli/agent-cli), [Smart wallets](https://developers.stellar.org/docs/build/guides/contract-accounts/smart-wallets), [Smart Account Kit](https://github.com/stellar/smart-account-kit)

- **MPP Charge:** each HTTP request can trigger a Soroban SAC token transfer. Pull mode lets the server broadcast signed auth entries; push mode lets a client broadcast and send a signed transaction hash for verification.
- **MPP Session:** fund a one-way payment channel once, then make high-frequency off-chain payments with signed cumulative commitments; server settles by closing the channel.
- **Agent CLI allowances:** `stellar token approve` enforces a capped, time-bound on-chain allowance; `--build-only` drafts an unsigned transaction for a human/air-gapped signer; JSON output and diagnostic errors are agent-friendly.
- **Smart accounts:** programmable `__check_auth` supports passkeys/WebAuthn, Ed25519/delegated signers, target-contract context rules, expiry, threshold policies, and spending limits. The Smart Account Kit also supports fee-sponsored relaying.

## Smallest credible demo flow

1. Buyer creates a job with `amount`, `recipient`, `expiry`, `deliverable_hash`, and optional milestone schedule in a Soroban escrow contract.
2. Buyer approves a scoped smart-account allowance; a passkey signs the task mandate.
3. A service agent calls an MPP-protected API. MPP Session handles repeated calls; each receipt includes task ID, request hash, cost, and cumulative total.
4. Service posts an output hash and receipt. The escrow releases at milestone or refunds on expiry; a human can open a dispute before the deadline.
5. Dashboard verifies contract events, receipt signatures, and the final transaction hash. It exports an invoice/reconciliation record for the buyer.

Keep the hackathon implementation on testnet and small balances; mark any mocked oracle, dispute arbitration, or cross-chain connector explicitly in the README.
