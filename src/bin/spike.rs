use sponsorsafe::tx::{hash_bytes, minimum_fee_bid, InnerTransaction, Operation, SpikeConfig, SpikeEvidence};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "--offline".into());
    if mode == "--live" {
        eprintln!("live testnet execution is intentionally disabled in this secret-free spike");
        eprintln!("provide disposable local secrets and a documented fixture before enabling the live adapter");
        std::process::exit(2);
    }
    if mode != "--offline" {
        eprintln!("usage: sponsorsafe-spike [--offline|--live]");
        std::process::exit(2);
    }

    let config = SpikeConfig {
        network_passphrase: "Test SDF Network ; September 2015".into(),
        sponsor_public: "GSPONSOR".into(),
        agent_public: "GAGENT".into(),
        destination: "GDESTINATION".into(),
        usdc_issuer: "GUSDCISSUER".into(),
        max_fee_stroops: 10_000,
    };
    let inner = InnerTransaction {
        format_version: 1,
        network_passphrase: config.network_passphrase.clone(),
        source: config.agent_public.clone(),
        sequence: 42,
        inner_fee_stroops: 300,
        min_ledger: 1_000,
        max_ledger: 1_010,
        operation_sources: vec![None, None, None],
        operations: vec![
            Operation::Payment {
                asset_code: "USDC".into(),
                issuer: config.usdc_issuer.clone(),
                amount: "12.34".into(),
                destination: config.destination.clone(),
                source: None,
            },
            Operation::ChangeTrust {
                asset_code: "USDC".into(),
                issuer: config.usdc_issuer.clone(),
                limit: "0".into(),
                source: None,
            },
            Operation::AccountMerge {
                destination: config.destination.clone(),
                source: None,
            },
        ],
    };
    inner.validate_shape(&config).expect("offline fixture shape");
    let bytes = inner.canonical_bytes().expect("offline fixture encoding");
    let round_trip = InnerTransaction::decode_and_round_trip(&bytes).expect("round trip");
    assert_eq!(inner, round_trip);
    let inner_hash = inner.hash_hex().expect("inner hash");
    let minimum_bid = minimum_fee_bid(inner.operations.len(), 100, inner.inner_fee_stroops)
        .expect("fee minimum");
    let evidence = SpikeEvidence {
        schema_version: "1.0".into(),
        verification: "simulated".into(),
        result_meta_present: false,
        inner_hash,
        outer_hash: hash_bytes(b"offline outer envelope placeholder"),
        inclusion_ledger: 1_005,
        result_code: "tx_success".into(),
        payment_amount: Some("12.34".into()),
        actual_fee_stroops: minimum_bid,
        source_absent: true,
        sponsor_before_num_sponsoring: 3,
        sponsor_after_num_sponsoring: 0,
    };
    // This object is a fixture for judge rehearsal. It is not a ledger claim.
    evidence.validate_fixture().expect("fixture evidence shape");
    println!("offline fixture (simulated; no ledger submission)");
    println!("inner_hash={}", evidence.inner_hash);
    println!("minimum_fee_bid_stroops={minimum_bid}");
    println!("{}", evidence.public_json());
}

