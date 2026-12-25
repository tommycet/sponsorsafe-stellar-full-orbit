# ProofOrbit (working title): policy and conditional settlement for Stellar agents

## Thesis

Agents should not hold a hot wallet. They should receive an expiring capability that states who they can pay, how much, for what purpose, and under which evidence conditions. Stellar already exposes Soroban account authorization, delegated authentication, SAC allowances, x402/MPP and cheap final settlement; ProofOrbit combines them around the missing liability/provenance layer.

## What the demo proves

1. Owner creates a passkey-backed Soroban `PolicyVault` and deposits test USDC/XLM.
2. Owner grants an agent session capability: recipient, asset, max per call, rolling/day cap, call count, purpose hash, expiry and optional attestation requirement.
3. A machine-checkable API call (x402/MPP-style) settles automatically through SAC `transfer_from` when the cap and recipient match.
4. Wrong-recipient, over-cap, expired or replayed requests fail on-chain with a reason.
5. A subjective job creates escrow with deliverable hash, verifier key and deadline. A valid signed attestation releases funds; invalid/missing evidence refunds after timeout.
6. The UI shows a receipt timeline: capability, agent, request/context hash, policy version, attestation, settlement/refund; owner can revoke the capability.

## Stellar implementation

- Soroban custom account / `__check_auth` checks delegated session signatures and auth context.
- Protocol 27 delegated authentication for session keys; running totals in contract storage for rolling limits.
- SAC `approve` / `transfer_from` for USDC/XLM, with ledger expiry.
- Soroban events for receipts; publish source/build to Stellar Registry if time permits.
- Use a deterministic demo agent and signed verifier service; avoid claiming TEE unless implemented.
- Testnet only and small balances, per the hackathon resources warning that smart-account kits are not publicly audited.

## Why now / evidence

Recent HN threads flag agent-purchase liability, untrusted text triggering trusted payments, coarse merchant categories, and cloud-AI privacy. Social discussions ask for cross-rail caps, one-time recipient-scoped keys, escrow/review windows and provenance. Stellar's own CLI docs state no built-in caps/allowlists/threat scanning; policy must be added at protocol/workflow layer. Hackathon ideas already list plain agent wallets and registries as common, so the differentiated feature is evidence-gated settlement and auditable ‘why’ receipts.

## Judging fit

- Working product (30): deployed testnet contract, rejection/refund cases, one-command demo and transaction hashes.
- Innovation (25): combines delegated auth + policy + provenance + conditional escrow in one Stellar-native flow.
- Market fit (25): API/compute vendors, enterprise agent operators, and agent marketplaces need capped spend and buyer protection.
- Code quality (20): Rust modules, explicit typed errors, auth/limit/escrow tests, reproducible README.
