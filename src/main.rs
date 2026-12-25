use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const INDEX: &str = include_str!("../assets/index.html");
const PROOF_PATH: &str = "artifacts/live-proof.json";

fn proof_json() -> String {
    fs::read_to_string(PROOF_PATH).unwrap_or_else(|_| {
        r#"{"verification":"unavailable","message":"Run the disposable testnet helper first."}"#.to_string()
    })
}

fn response(status: &str, content_type: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.as_bytes().len()
    )
    .into_bytes()
}

fn handle(mut stream: TcpStream) {
    let mut buffer = [0u8; 4096];
    let Ok(size) = stream.read(&mut buffer) else { return };
    let request = String::from_utf8_lossy(&buffer[..size]);
    let path = request.lines().next().and_then(|line| line.split_whitespace().nth(1)).unwrap_or("/");
    let (status, content_type, body) = match path {
        "/" | "/index.html" => ("200 OK", "text/html; charset=utf-8", INDEX.to_string()),
        "/api/proof" => ("200 OK", "application/json; charset=utf-8", proof_json()),
        _ => ("404 Not Found", "text/plain; charset=utf-8", "Not found".to_string()),
    };
    let _ = stream.write_all(&response(status, content_type, &body));
}

fn serve(bind: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(bind)?;
    println!("SponsorSafe console: http://{bind}");
    println!("Evidence endpoint: http://{bind}/api/proof");
    for stream in listener.incoming() {
        if let Ok(stream) = stream { handle(stream); }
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

