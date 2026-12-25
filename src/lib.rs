//! SponsorSafe's deterministic transaction and evidence primitives.
//!
//! This first vertical slice deliberately does not sign or submit a transaction.
//! It provides the pure checks that the live adapter must satisfy before a
//! sponsor key is ever used. Live success is accepted only from public ledger
//! evidence; the offline fixture is never labelled as testnet evidence.

pub mod tx;
pub mod gate;

