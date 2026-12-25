use sponsorsafe::tx::{hash_bytes, minimum_fee_bid, EvidenceError, InnerTransaction, Operation, SpikeConfig, SpikeEvidence};

fn config() -> SpikeConfig {
    SpikeConfig {
        network_passphrase: "Test SDF Network ; September 2015".into(),
        sponsor_public: "GSPONSOR".into(),
        agent_public: "GAGENT".into(),
        destination: "GDESTINATION".into(),
        usdc_issuer: "GUSDCISSUER".into(),
        max_fee_stroops: 10_000,
    }
}

#[test]
fn canonical_closeout_is_ordered_and_round_trips() {
    let cfg = config();
    let inner = InnerTransaction {
        format_version: 1,
        network_passphrase: cfg.network_passphrase.clone(),
        source: cfg.agent_public.clone(),
        sequence: 8,
        inner_fee_stroops: 300,
        min_ledger: 20,
        max_ledger: 30,
        operation_sources: vec![None, None, None],
        operations: vec![
            Operation::Payment {
                asset_code: "USDC".into(),
                issuer: cfg.usdc_issuer.clone(),
                amount: "5.00".into(),
                destination: cfg.destination.clone(),
                source: None,
            },
            Operation::ChangeTrust {
                asset_code: "USDC".into(),
                issuer: cfg.usdc_issuer.clone(),
                limit: "0".into(),
                source: None,
            },
            Operation::AccountMerge {
                destination: cfg.destination.clone(),
                source: None,
            },
        ],
    };
    inner.validate_shape(&cfg).unwrap();
    let bytes = inner.canonical_bytes().unwrap();
    assert_eq!(InnerTransaction::decode_and_round_trip(&bytes).unwrap(), inner);
}

#[test]
fn operation_sources_must_be_absent() {
    let cfg = config();
    let inner = InnerTransaction {
        format_version: 1,
        network_passphrase: cfg.network_passphrase.clone(),
        source: cfg.agent_public.clone(),
        sequence: 8,
        inner_fee_stroops: 300,
        min_ledger: 20,
        max_ledger: 30,
        operation_sources: vec![Some("GOTHER".into()), None],
        operations: vec![
            Operation::ChangeTrust {
                asset_code: "USDC".into(),
                issuer: cfg.usdc_issuer.clone(),
                limit: "0".into(),
                source: Some("GOTHER".into()),
            },
            Operation::AccountMerge {
                destination: cfg.destination.clone(),
                source: None,
            },
        ],
    };
    assert!(inner.validate_shape(&cfg).is_err());
}

#[test]
fn zero_balance_closeout_is_change_trust_then_merge_only() {
    let cfg = config();
    let inner = InnerTransaction {
        format_version: 1,
        network_passphrase: cfg.network_passphrase.clone(),
        source: cfg.agent_public.clone(),
        sequence: 9,
        inner_fee_stroops: 200,
        min_ledger: 20,
        max_ledger: 30,
        operation_sources: vec![None, None],
        operations: vec![
            Operation::ChangeTrust { asset_code: "USDC".into(), issuer: cfg.usdc_issuer.clone(), limit: "0".into(), source: None },
            Operation::AccountMerge { destination: cfg.destination.clone(), source: None },
        ],
    };
    assert!(inner.validate_shape(&cfg).is_ok());
}

#[test]
fn payment_after_trustline_delete_is_rejected() {
    let cfg = config();
    let inner = InnerTransaction {
        format_version: 1,
        network_passphrase: cfg.network_passphrase.clone(),
        source: cfg.agent_public.clone(),
        sequence: 9,
        inner_fee_stroops: 300,
        min_ledger: 20,
        max_ledger: 30,
        operation_sources: vec![None, None, None],
        operations: vec![
            Operation::ChangeTrust { asset_code: "USDC".into(), issuer: cfg.usdc_issuer.clone(), limit: "0".into(), source: None },
            Operation::Payment { asset_code: "USDC".into(), issuer: cfg.usdc_issuer.clone(), amount: "1.00".into(), destination: cfg.destination.clone(), source: None },
            Operation::AccountMerge { destination: cfg.destination.clone(), source: None },
        ],
    };
    assert!(inner.validate_shape(&cfg).is_err());
}

#[test]
fn fee_bump_minimum_uses_both_constraints() {
    assert_eq!(minimum_fee_bid(3, 100, 300).unwrap(), 400);
    assert_eq!(minimum_fee_bid(3, 100, 401).unwrap(), 535);
}

#[test]
fn hash_is_sha256_compatible() {
    assert_eq!(hash_bytes(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}

#[test]
fn success_evidence_requires_result_meta_and_accounting() {
    let evidence = SpikeEvidence {
        schema_version: "1.0".into(),
        verification: "verified".into(),
        result_meta_present: true,
        inner_hash: "a".repeat(64),
        outer_hash: "b".repeat(64),
        inclusion_ledger: 55,
        result_code: "tx_success".into(),
        payment_amount: Some("5.00".into()),
        actual_fee_stroops: 400,
        source_absent: true,
        sponsor_before_num_sponsoring: 3,
        sponsor_after_num_sponsoring: 0,
    };
    assert!(evidence.validate_success().is_ok());

    let mut bad = evidence.clone();
    bad.source_absent = false;
    assert_eq!(bad.validate_success(), Err(EvidenceError::Missing("source_absent=true")));
}

#[test]
#[ignore = "requires disposable credentials and public testnet evidence"]
fn live_testnet_closeout_requires_explicit_public_proof() {
    let path = std::env::var("SPONSORSAFE_LIVE_PROOF")
        .expect("set SPONSORSAFE_LIVE_PROOF to a sanitized proof JSON file");
    let json = std::fs::read_to_string(path).expect("read sanitized live proof");
    assert!(json.contains("\"schema_version\": \"1.0\""));
    assert!(json.contains("\"result_code\": \"tx_success\""));
    assert!(json.contains("\"source_absent\": true"));
}

