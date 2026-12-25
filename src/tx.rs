use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpikeConfig {
    pub network_passphrase: String,
    pub sponsor_public: String,
    pub agent_public: String,
    pub destination: String,
    pub usdc_issuer: String,
    pub max_fee_stroops: u64,
}

impl SpikeConfig {
    pub fn validate_public_inputs(&self) -> Result<(), TxError> {
        for (name, value) in [("network_passphrase", &self.network_passphrase), ("sponsor_public", &self.sponsor_public), ("agent_public", &self.agent_public), ("destination", &self.destination), ("usdc_issuer", &self.usdc_issuer)] {
            if value.trim().is_empty() { return Err(TxError::InvalidInput(format!("{name} is empty"))); }
        }
        if self.max_fee_stroops == 0 { return Err(TxError::InvalidInput("max_fee_stroops must be positive".into())); }
        if self.agent_public == self.destination || self.agent_public == self.sponsor_public || self.sponsor_public == self.destination { return Err(TxError::InvalidInput("agent, destination, and sponsor must be distinct".into())); }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Payment { asset_code: String, issuer: String, amount: String, destination: String, source: Option<String> },
    ChangeTrust { asset_code: String, issuer: String, limit: String, source: Option<String> },
    AccountMerge { destination: String, source: Option<String> },
}

impl Operation {
    pub fn source(&self) -> Option<&str> { match self { Self::Payment { source, .. } | Self::ChangeTrust { source, .. } | Self::AccountMerge { source, .. } => source.as_deref() } }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerTransaction {
    pub format_version: u8,
    pub network_passphrase: String,
    pub source: String,
    pub sequence: u64,
    pub inner_fee_stroops: u64,
    pub min_ledger: u32,
    pub max_ledger: u32,
    pub operation_sources: Vec<Option<String>>,
    pub operations: Vec<Operation>,
}

impl InnerTransaction {
    /// Deterministic dependency-free envelope for the offline spike. The live
    /// adapter must replace this with canonical Stellar Transaction XDR.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, TxError> {
        if self.operations.len() != self.operation_sources.len() || self.operations.len() > u8::MAX as usize { return Err(TxError::InvalidInput("operation source vector does not match operations".into())); }
        let mut out = Vec::from(&b"SSV1"[..]); out.push(self.format_version);
        put_string(&mut out, &self.network_passphrase)?; put_string(&mut out, &self.source)?;
        out.extend(self.sequence.to_be_bytes()); out.extend(self.inner_fee_stroops.to_be_bytes()); out.extend(self.min_ledger.to_be_bytes()); out.extend(self.max_ledger.to_be_bytes()); out.push(self.operations.len() as u8);
        for (op, explicit_source) in self.operations.iter().zip(&self.operation_sources) {
            if explicit_source.is_some() || op.source().is_some() { return Err(TxError::InvalidInput("operation source must be absent".into())); }
            match op {
                Operation::Payment { asset_code, issuer, amount, destination, source } => { out.push(1); put_string(&mut out, asset_code)?; put_string(&mut out, issuer)?; put_string(&mut out, amount)?; put_string(&mut out, destination)?; put_optional_string(&mut out, source)?; }
                Operation::ChangeTrust { asset_code, issuer, limit, source } => { out.push(2); put_string(&mut out, asset_code)?; put_string(&mut out, issuer)?; put_string(&mut out, limit)?; put_optional_string(&mut out, source)?; }
                Operation::AccountMerge { destination, source } => { out.push(3); put_string(&mut out, destination)?; put_optional_string(&mut out, source)?; }
            }
        }
        Ok(out)
    }

    pub fn hash_hex(&self) -> Result<String, TxError> { Ok(hash_bytes(&self.canonical_bytes()?)) }

    pub fn decode_and_round_trip(bytes: &[u8]) -> Result<Self, TxError> {
        let mut c = Cursor { bytes, pos: 0 };
        if c.take(4)? != b"SSV1" { return Err(TxError::Encoding("invalid envelope magic".into())); }
        let format_version = c.u8()?; let network_passphrase = c.string()?; let source = c.string()?;
        let sequence = c.u64()?; let inner_fee_stroops = c.u64()?; let min_ledger = c.u32()?; let max_ledger = c.u32()?; let count = c.u8()? as usize;
        let mut operations = Vec::with_capacity(count); let mut operation_sources = Vec::with_capacity(count);
        for _ in 0..count {
            let tag = c.u8()?;
            let operation = match tag {
                1 => Operation::Payment { asset_code: c.string()?, issuer: c.string()?, amount: c.string()?, destination: c.string()?, source: c.optional_string()? },
                2 => Operation::ChangeTrust { asset_code: c.string()?, issuer: c.string()?, limit: c.string()?, source: c.optional_string()? },
                3 => Operation::AccountMerge { destination: c.string()?, source: c.optional_string()? },
                _ => return Err(TxError::Encoding("unknown operation tag".into())),
            };
            operation_sources.push(None); operations.push(operation);
        }
        if c.pos != bytes.len() { return Err(TxError::Encoding("trailing envelope bytes".into())); }
        let value = Self { format_version, network_passphrase, source, sequence, inner_fee_stroops, min_ledger, max_ledger, operation_sources, operations };
        if value.canonical_bytes()? != bytes { return Err(TxError::Encoding("envelope is not canonical byte-for-byte".into())); }
        Ok(value)
    }

    pub fn validate_shape(&self, config: &SpikeConfig) -> Result<(), TxError> {
        config.validate_public_inputs()?;
        if self.format_version != 1 { return Err(TxError::InvalidInput("unsupported envelope version".into())); }
        if self.network_passphrase != config.network_passphrase { return Err(TxError::InvalidInput("network passphrase mismatch".into())); }
        if self.source != config.agent_public { return Err(TxError::InvalidInput("inner source is not the agent".into())); }
        if self.sequence == 0 || self.inner_fee_stroops == 0 || self.inner_fee_stroops > config.max_fee_stroops { return Err(TxError::InvalidInput("sequence or inner fee is outside the acknowledged bound".into())); }
        if self.min_ledger == 0 || self.max_ledger <= self.min_ledger { return Err(TxError::InvalidInput("finite ledger bounds are required".into())); }
        if (self.operations.len() != 2 && self.operations.len() != 3) || self.operations.len() != self.operation_sources.len() { return Err(TxError::InvalidInput("closeout must contain two or three operations".into())); }
        if self.operations.iter().any(|op| op.source().is_some()) || self.operation_sources.iter().any(Option::is_some) { return Err(TxError::InvalidInput("closeout operations must use the inner source implicitly".into())); }
        if !matches!(self.operations.last(), Some(Operation::AccountMerge { .. })) { return Err(TxError::InvalidInput("AccountMerge must be final".into())); }
        if self.operations.len() == 3 && !matches!(&self.operations[0], Operation::Payment { .. }) { return Err(TxError::InvalidInput("nonzero closeout must begin with Payment".into())); }
        let trust_index = if self.operations.len() == 3 { 1 } else { 0 };
        if !matches!(&self.operations[trust_index], Operation::ChangeTrust { .. }) { return Err(TxError::InvalidInput("ChangeTrust(0) must precede AccountMerge".into())); }
        if !matches!(&self.operations[trust_index + 1], Operation::AccountMerge { .. }) { return Err(TxError::InvalidInput("AccountMerge must be final".into())); }
        for (index, op) in self.operations.iter().enumerate() {
            match op {
                Operation::Payment { asset_code, issuer, destination, amount, .. } if self.operations.len() == 3 && index == 0 && asset_code == "USDC" && issuer == &config.usdc_issuer && destination == &config.destination && valid_positive_usdc_amount(amount) => {}
                Operation::ChangeTrust { asset_code, issuer, limit, .. } if index == trust_index && asset_code == "USDC" && issuer == &config.usdc_issuer && limit == "0" => {}
                Operation::AccountMerge { destination, .. } if index == trust_index + 1 && destination == &config.destination => {}
                _ => return Err(TxError::InvalidInput("unsupported operation in closeout plan".into())),
            }
        }
        Ok(())
    }
}

pub fn minimum_fee_bid(inner_operation_count: usize, base_fee: u64, inner_fee: u64) -> Result<u64, TxError> {
    if inner_operation_count == 0 || base_fee == 0 || inner_fee == 0 { return Err(TxError::InvalidInput("operation count and fees must be positive".into())); }
    let n = inner_operation_count as u128; let bid = ((n + 1) * base_fee as u128).max(((n + 1) * inner_fee as u128).div_ceil(n)); u64::try_from(bid).map_err(|_| TxError::Overflow)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpikeEvidence { pub schema_version: String, pub verification: String, pub result_meta_present: bool, pub inner_hash: String, pub outer_hash: String, pub inclusion_ledger: u32, pub result_code: String, pub payment_amount: Option<String>, pub actual_fee_stroops: u64, pub source_absent: bool, pub sponsor_before_num_sponsoring: u32, pub sponsor_after_num_sponsoring: u32 }
impl SpikeEvidence {
    pub fn validate_fixture(&self) -> Result<(), EvidenceError> { self.validate_common(false) }
    pub fn validate_success(&self) -> Result<(), EvidenceError> { self.validate_common(true) }
    fn validate_common(&self, require_verified: bool) -> Result<(), EvidenceError> {
        if self.schema_version != "1.0" { return Err(EvidenceError::Missing("schema_version 1.0")); }
        if require_verified && self.verification != "verified" { return Err(EvidenceError::Missing("verification=verified")); }
        if !require_verified && self.verification != "simulated" { return Err(EvidenceError::Missing("verification=simulated")); }
        if require_verified && !self.result_meta_present { return Err(EvidenceError::Missing("result_meta_present=true")); }
        for (name, value) in [("inner_hash", &self.inner_hash), ("outer_hash", &self.outer_hash)] { if !is_hash(value) { return Err(EvidenceError::Missing(name)); } }
        if self.inclusion_ledger == 0 { return Err(EvidenceError::Missing("inclusion_ledger")); }
        if self.result_code != "tx_success" { return Err(EvidenceError::Result(self.result_code.clone())); }
        if !self.source_absent { return Err(EvidenceError::Missing("source_absent=true")); }
        if self.actual_fee_stroops == 0 { return Err(EvidenceError::Missing("actual_fee_stroops")); }
        if self.sponsor_before_num_sponsoring != self.sponsor_after_num_sponsoring.saturating_add(3) { return Err(EvidenceError::SponsorAccounting); }
        if self.payment_amount.as_deref().is_some_and(|amount| !valid_positive_usdc_amount(amount)) { return Err(EvidenceError::Missing("positive canonical payment_amount")); }
        Ok(())
    }
    pub fn public_json(&self) -> String {
        let amount = self.payment_amount.as_deref().map(json_quote).unwrap_or_else(|| "null".into());
        format!("{{\n  \"schema_version\": \"{}\",\n  \"verification\": \"{}\",\n  \"result_meta_present\": {},\n  \"inner_hash\": \"{}\",\n  \"outer_hash\": \"{}\",\n  \"inclusion_ledger\": {},\n  \"result_code\": \"{}\",\n  \"payment_amount\": {},\n  \"actual_fee_stroops\": {},\n  \"source_absent\": {},\n  \"sponsor_before_num_sponsoring\": {},\n  \"sponsor_after_num_sponsoring\": {}\n}}", json_escape(&self.schema_version), json_escape(&self.verification), self.result_meta_present, json_escape(&self.inner_hash), json_escape(&self.outer_hash), self.inclusion_ledger, json_escape(&self.result_code), amount, self.actual_fee_stroops, self.source_absent, self.sponsor_before_num_sponsoring, self.sponsor_after_num_sponsoring)
    }
}

fn put_string(out: &mut Vec<u8>, value: &str) -> Result<(), TxError> { let len = u32::try_from(value.len()).map_err(|_| TxError::Overflow)?; out.extend(len.to_be_bytes()); out.extend(value.as_bytes()); Ok(()) }
fn put_optional_string(out: &mut Vec<u8>, value: &Option<String>) -> Result<(), TxError> { match value { None => out.push(0), Some(v) => { out.push(1); put_string(out, v)?; } } Ok(()) }
struct Cursor<'a> { bytes: &'a [u8], pos: usize }
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], TxError> { if self.pos + n > self.bytes.len() { return Err(TxError::Encoding("truncated envelope".into())); } let s=&self.bytes[self.pos..self.pos+n]; self.pos+=n; Ok(s) }
    fn u8(&mut self) -> Result<u8, TxError> { Ok(self.take(1)?[0]) }
    fn u32(&mut self) -> Result<u32, TxError> { Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap())) }
    fn u64(&mut self) -> Result<u64, TxError> { Ok(u64::from_be_bytes(self.take(8)?.try_into().unwrap())) }
    fn string(&mut self) -> Result<String, TxError> { let len=self.u32()? as usize; String::from_utf8(self.take(len)?.to_vec()).map_err(|_| TxError::Encoding("invalid utf8".into())) }
    fn optional_string(&mut self) -> Result<Option<String>, TxError> { match self.u8()? { 0=>Ok(None), 1=>Ok(Some(self.string()?)), _=>Err(TxError::Encoding("invalid optional string marker".into())) } }
}
fn json_escape(value: &str) -> String { value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n") }
fn json_quote(value: &str) -> String { format!("\"{}\"", json_escape(value)) }
fn is_hash(value: &str) -> bool { value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()) }
fn valid_positive_usdc_amount(value: &str) -> bool {
    let mut parts = value.split('.');
    let whole = parts.next().unwrap_or_default();
    let fraction = parts.next();
    if parts.next().is_some() || whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) { return false; }
    if fraction.is_some_and(|f| f.is_empty() || f.len() > 7 || !f.chars().all(|c| c.is_ascii_digit())) { return false; }
    let whole_value = whole.parse::<u128>().ok();
    let fraction_nonzero = fraction.is_some_and(|f| f.chars().any(|c| c != '0'));
    whole_value.is_some_and(|amount| amount > 0) || (whole_value == Some(0) && fraction_nonzero)
}

pub fn hash_bytes(input: &[u8]) -> String {
    const K:[u32;64]=[0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut data=input.to_vec(); let bit_len=(data.len() as u64)*8; data.push(0x80); while data.len()%64!=56 { data.push(0); } data.extend(bit_len.to_be_bytes());
    let mut h=[0x6a09e667u32,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    for chunk in data.chunks_exact(64) { let mut w=[0u32;64]; for i in 0..16 { w[i]=u32::from_be_bytes(chunk[i*4..i*4+4].try_into().unwrap()); } for i in 16..64 { let s0=w[i-15].rotate_right(7)^w[i-15].rotate_right(18)^(w[i-15]>>3); let s1=w[i-2].rotate_right(17)^w[i-2].rotate_right(19)^(w[i-2]>>10); w[i]=w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1); } let (mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut hh)=(h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]); for i in 0..64 { let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25); let ch=(e&f)^((!e)&g); let t1=hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]); let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22); let maj=(a&b)^(a&c)^(b&c); let t2=s0.wrapping_add(maj); hh=g;g=f;f=e;e=d.wrapping_add(t1);d=c;c=b;b=a;a=t1.wrapping_add(t2); } h[0]=h[0].wrapping_add(a);h[1]=h[1].wrapping_add(b);h[2]=h[2].wrapping_add(c);h[3]=h[3].wrapping_add(d);h[4]=h[4].wrapping_add(e);h[5]=h[5].wrapping_add(f);h[6]=h[6].wrapping_add(g);h[7]=h[7].wrapping_add(hh); }
    let mut out=String::new(); for word in h { out.push_str(&format!("{word:08x}")); } out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxError { InvalidInput(String), Encoding(String), Overflow }
impl fmt::Display for TxError { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { match self { Self::InvalidInput(m)|Self::Encoding(m)=>f.write_str(m), Self::Overflow=>f.write_str("numeric overflow") } } }
impl std::error::Error for TxError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceError { Missing(&'static str), Result(String), SponsorAccounting }
impl fmt::Display for EvidenceError { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { match self { Self::Missing(field)=>write!(f,"missing evidence field: {field}"), Self::Result(code)=>write!(f,"transaction result is {code}"), Self::SponsorAccounting=>f.write_str("sponsor numSponsoring did not decrease") } } }
impl std::error::Error for EvidenceError {}
