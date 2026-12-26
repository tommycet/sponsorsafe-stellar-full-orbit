use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use sponsorsafe::gate::{Decision, Gate, RequestKind};

const INDEX: &str = include_str!("../assets/index.html");
const STYLES: &str = include_str!("../assets/styles.css");
const SCRIPT: &str = include_str!("../assets/main.js");
const RECEIPT: &str = include_str!("../assets/receipt.html");
const RECEIPT_SCRIPT: &str = include_str!("../assets/receipt.js");
const LOGO: &[u8] = include_bytes!("../assets/logo.webp");
const PROOF_PATH: &str = "artifacts/live-proof.json";
const GATE_PATH: &str = "permit-store/gate.json";

fn proof_json() -> String {
    fs::read_to_string(PROOF_PATH).unwrap_or_else(|_| {
        r#"{"verification":"unavailable","message":"Run the disposable testnet helper first."}"#.to_string()
    })
}

fn proof_verified() -> bool {
    let proof = proof_json();
    proof.contains("\"verification\": \"verified\"")
        && proof.contains("\"result_meta_present\": true")
        && proof.contains("\"agent_absent_after\": true")
}

fn load_gate() -> Gate {
    let verified = proof_verified();
    let Ok(state) = fs::read_to_string(GATE_PATH) else { return Gate::new(verified) };
    Gate::from_state(state.contains("\"paused\":true"), state.contains("\"closeout_consumed\":true"), verified)
}

fn persist_gate(gate: Gate) {
    let _ = fs::create_dir_all("permit-store");
    let temp = format!("{GATE_PATH}.tmp");
    if fs::write(&temp, gate.json()).is_ok() { let _ = fs::rename(temp, GATE_PATH); }
}

fn verify_public_proof() -> (String, String, String) {
    let result = Command::new("node").args(["scripts/verify-proof.mjs"]).output();
    match result {
        Ok(output) if output.status.success() => (
            "200 OK".to_string(),
            "application/json; charset=utf-8".to_string(),
            String::from_utf8_lossy(&output.stdout).to_string(),
        ),
        Ok(output) => {
            let detail = String::from_utf8_lossy(&output.stderr).replace(['\\', '"', '\n', '\r'], " ");
            ("502 Bad Gateway".to_string(), "application/json; charset=utf-8".to_string(), format!(r#"{{"verified":false,"error":"{}"}}"#, detail.trim()))
        }
        Err(error) => ("503 Service Unavailable".to_string(), "application/json; charset=utf-8".to_string(), format!(r#"{{"verified":false,"error":"{}"}}"#, error.to_string().replace(['\\', '"'], " "))),
    }
}

fn decision_name(decision: Decision) -> &'static str {
    match decision {
        Decision::AllowedOrdinary => "allowed_ordinary",
        Decision::DeniedPaused => "denied_paused",
        Decision::AllowedCloseout => "allowed_closeout_permit",
        Decision::DeniedCloseoutConsumed => "denied_closeout_consumed",
        Decision::DeniedUnverified => "denied_unverified_proof",
    }
}

fn response(status: &str, content_type: &str, body: &str) -> Vec<u8> {
    response_bytes(status, content_type, body.as_bytes())
}

fn response_bytes(status: &str, content_type: &str, body: &[u8]) -> Vec<u8> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    ).into_bytes();
    head.extend_from_slice(body);
    head
}

fn handle(mut stream: TcpStream, gate: &mut Gate) {
    let mut buffer = [0u8; 4096];
    let Ok(size) = stream.read(&mut buffer) else { return };
    let request = String::from_utf8_lossy(&buffer[..size]);
    let mut request_line = request.lines().next().unwrap_or("GET / HTTP/1.1").split_whitespace();
    let method = request_line.next().unwrap_or("GET");
    let path = request_line.next().unwrap_or("/");
    if method == "GET" && path == "/assets/logo.webp" {
        let _ = stream.write_all(&response_bytes("200 OK", "image/webp", LOGO));
        return;
    }
    if method == "GET" && path == "/api/verify" {
        let (status, content_type, body) = verify_public_proof();
        let _ = stream.write_all(&response(&status, &content_type, &body));
        return;
    }
    let (status, content_type, body) = match (method, path) {
        ("POST", "/api/reset") => { gate.reset(); persist_gate(*gate); ("200 OK", "application/json; charset=utf-8", format!("{{\"decision\":\"rearmed\",\"state\":{}}}", gate.json())) }
        ("POST", "/api/pause") => { gate.pause(); persist_gate(*gate); ("200 OK", "application/json; charset=utf-8", format!("{{\"decision\":\"paused\",\"state\":{}}}", gate.json())) }
        ("POST", "/api/resume") => { gate.resume(); persist_gate(*gate); ("200 OK", "application/json; charset=utf-8", format!("{{\"decision\":\"resumed\",\"state\":{}}}", gate.json())) }
        ("POST", "/api/request/ordinary") => { let decision = gate.decide(RequestKind::Ordinary); persist_gate(*gate); ("200 OK", "application/json; charset=utf-8", format!("{{\"decision\":\"{}\",\"state\":{}}}", decision_name(decision), gate.json())) }
        ("POST", "/api/request/closeout") => { let decision = gate.decide(RequestKind::Closeout); persist_gate(*gate); ("200 OK", "application/json; charset=utf-8", format!("{{\"decision\":\"{}\",\"state\":{}}}", decision_name(decision), gate.json())) }
        ("GET", "/api/state") => ("200 OK", "application/json; charset=utf-8", gate.json()),
        ("GET", "/") | ("GET", "/index.html") => ("200 OK", "text/html; charset=utf-8", INDEX.to_string()),
        ("GET", "/styles.css") => ("200 OK", "text/css; charset=utf-8", STYLES.to_string()),
        ("GET", "/main.js") => ("200 OK", "text/javascript; charset=utf-8", SCRIPT.to_string()),
        ("GET", "/receipt") | ("GET", "/receipt.html") => ("200 OK", "text/html; charset=utf-8", RECEIPT.to_string()),
        ("GET", "/receipt.js") => ("200 OK", "text/javascript; charset=utf-8", RECEIPT_SCRIPT.to_string()),
        ("GET", "/api/proof") => ("200 OK", "application/json; charset=utf-8", proof_json()),
        _ => ("404 Not Found", "text/plain; charset=utf-8", "Not found".to_string()),
    };
    let _ = stream.write_all(&response(status, content_type, &body));
}

fn serve(bind: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(bind)?;
    let mut gate = load_gate();
    println!("SponsorSafe console: http://{bind}");
    println!("Evidence endpoint: http://{bind}/api/proof");
    for stream in listener.incoming() {
        if let Ok(stream) = stream { handle(stream, &mut gate); }
    }
    Ok(())
}

fn demo() {
    let proof = proof_json();
    println!("SponsorSafe — verified cooperative closeout");
    println!("Evidence: artifacts/live-proof.json");
    println!("{proof}");
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("serve") => {
            let bind = args.next().unwrap_or_else(|| "127.0.0.1:8787".to_string());
            serve(&bind).expect("serve console");
        }
        Some("demo") | None => demo(),
        Some(command) => {
            eprintln!("unknown command: {command}; use `demo` or `serve [127.0.0.1:8787]`");
            std::process::exit(2);
        }
    }
}

