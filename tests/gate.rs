use sponsorsafe::gate::{Decision, Gate, RequestKind};

#[test]
fn pause_denies_only_new_ordinary_requests() {
    let mut gate = Gate::new(true);
    assert_eq!(gate.decide(RequestKind::Ordinary), Decision::AllowedOrdinary);
    gate.pause();
    assert_eq!(gate.decide(RequestKind::Ordinary), Decision::DeniedPaused);
    assert_eq!(gate.decide(RequestKind::Closeout), Decision::AllowedCloseout);
    assert_eq!(gate.decide(RequestKind::Closeout), Decision::DeniedCloseoutConsumed);
    gate.resume();
    assert_eq!(gate.decide(RequestKind::Ordinary), Decision::AllowedOrdinary);
}

#[test]
fn unverified_closeout_cannot_be_admitted() {
    let mut gate = Gate::new(false);
    gate.pause();
    assert_eq!(gate.decide(RequestKind::Closeout), Decision::DeniedUnverified);
}

#[test]
fn reset_rearms_the_local_demo_without_changing_proof_status() {
    let mut gate = Gate::new(true);
    gate.pause();
    assert_eq!(gate.decide(RequestKind::Closeout), Decision::AllowedCloseout);
    gate.reset();
    assert!(!gate.paused());
    assert!(!gate.closeout_consumed());
    assert!(gate.proof_verified());
}
