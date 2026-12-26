#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind { Ordinary, Closeout }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { AllowedOrdinary, DeniedPaused, AllowedCloseout, DeniedCloseoutConsumed, DeniedUnverified }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { paused: bool, closeout_consumed: bool, proof_verified: bool }

impl Gate {
    pub const fn new(proof_verified: bool) -> Self { Self { paused: false, closeout_consumed: false, proof_verified } }
    pub const fn from_state(paused: bool, closeout_consumed: bool, proof_verified: bool) -> Self { Self { paused, closeout_consumed, proof_verified } }
    pub const fn paused(self) -> bool { self.paused }
    pub const fn closeout_consumed(self) -> bool { self.closeout_consumed }
    pub const fn proof_verified(self) -> bool { self.proof_verified }
    pub fn pause(&mut self) { self.paused = true; }
    pub fn resume(&mut self) { self.paused = false; }
    pub fn reset(&mut self) { self.paused = false; self.closeout_consumed = false; }
    pub fn decide(&mut self, kind: RequestKind) -> Decision {
        match kind {
            RequestKind::Ordinary if self.paused => Decision::DeniedPaused,
            RequestKind::Ordinary => Decision::AllowedOrdinary,
            RequestKind::Closeout if !self.proof_verified => Decision::DeniedUnverified,
            RequestKind::Closeout if self.closeout_consumed => Decision::DeniedCloseoutConsumed,
            RequestKind::Closeout => { self.closeout_consumed = true; Decision::AllowedCloseout }
        }
    }
    pub fn json(self) -> String {
        format!("{{\"paused\":{},\"closeout_consumed\":{},\"proof_verified\":{}}}", self.paused, self.closeout_consumed, self.proof_verified)
    }
}

