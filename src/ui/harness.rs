//! GitHub #1312: test-only HTTP bridge for the release UI walkthrough. It serves the Workspace
//! document and answers its requests with the same `Room::dispatch` the native window uses, so a
//! headless browser drives the real UI against the real backend. Built only with `--features e2e`.
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::Arc,
};

/// The page bridge: `window.__acRequest(body)` posts to the harness and resolves with the reply text.
const SHIM: &str = "window.__acRequest=async body=>{const r=await fetch('/request',{method:'POST',headers:{'x-ac-token':TOKEN},body});const v=await r.json();if(!v.ok)throw new Error(v.error);return v.value;};";

/// `agentconductor ui-harness <root> <port> <token>`.
pub fn command(args: &[String]) -> Result<(), String> {
    let [root, port, token] = args else {
        return Err("usage: agentconductor ui-harness <root> <port> <token>".into());
    };
    let port = port
        .parse()
        .map_err(|_| "ui-harness: port must be a number".to_owned())?;
    serve(Path::new(root), port, token)
}

/// Serves `root` as the Workspace surface on 127.0.0.1:`port` (0 picks a free port) until `/shutdown`.
pub fn serve(root: &Path, port: u16, token: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let room = Arc::new(super::Room::startup(root, &exe)?);
    // Like `ui-new`: the opened folder is a saved workspace, so no "new workspace" prompt appears.
    if let Ok(path) = root.canonicalize() {
        let _ = super::workspaces::remember(&path);
    }
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    println!("listening http://{address}/?t={token}");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    for stream in listener.incoming().flatten() {
        let (room, token) = (room.clone(), token.to_owned());
        std::thread::spawn(move || {
            let _ = answer(stream, &room, &token);
        });
    }
    Ok(())
}

fn answer(stream: TcpStream, room: &super::Room, token: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let (mut length, mut authorized) = (0usize, false);
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        let (name, value) = header.split_once(':').unwrap_or_default();
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => length = value.trim().parse().unwrap_or(0),
            "x-ac-token" => authorized = value.trim() == token,
            _ => {}
        }
    }
    let mut body = vec![0; length.min(1 << 20)];
    reader.read_exact(&mut body)?;
    let target = line.split_whitespace().nth(1).unwrap_or("/");
    let (status, kind, reply) = if line.starts_with("GET ") && target == format!("/?t={token}") {
        match room.document() {
            Ok(page) => (
                "200 OK",
                "text/html; charset=utf-8",
                page_with_bridge(&page, token),
            ),
            Err(error) => ("500 Internal Server Error", "text/plain", error),
        }
    } else if !authorized {
        ("403 Forbidden", "text/plain", "token required".to_owned())
    } else if target == "/request" {
        // The runner reads these lines to see which request kinds the walkthrough really sent.
        if let Ok(packet) = serde_json::from_slice::<serde_json::Value>(&body) {
            eprintln!("e2e-kind {}", packet["kind"].as_str().unwrap_or("?"));
            if let Some(inner) = packet["action"]["kind"].as_str() {
                eprintln!("e2e-kind {inner}");
            }
        }
        let value = room.dispatch(&body).map(|v| v.to_string());
        let reply = match value {
            Ok(value) => serde_json::json!({"ok": true, "value": value}),
            Err(error) => serde_json::json!({"ok": false, "error": error}),
        };
        ("200 OK", "application/json", reply.to_string())
    } else if target == "/state" {
        // The backend's own view, for checks the screen alone cannot show.
        let reply = room.dispatch(br#"{"kind":"snapshot"}"#);
        let reply = reply.unwrap_or_else(|error| serde_json::json!({ "error": error }));
        ("200 OK", "application/json", reply.to_string())
    } else if target == "/shutdown" {
        respond(&stream, "200 OK", "text/plain", "bye")?;
        std::process::exit(0);
    } else {
        ("404 Not Found", "text/plain", "not found".to_owned())
    };
    respond(&stream, status, kind, &reply)
}

fn respond(mut stream: &TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// The served page may call its own origin, and the bridge is defined before the page scripts run.
pub fn page_with_bridge(page: &str, token: &str) -> String {
    let nonce = page
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .unwrap_or_default();
    let shim = format!(
        "<script nonce=\"{nonce}\">const TOKEN={};{SHIM}</script>",
        serde_json::Value::String(token.into())
    );
    let page = page.replacen("connect-src 'none'", "connect-src 'self'", 1);
    match page.find("<script nonce=") {
        Some(at) => format!("{}{shim}{}", &page[..at], &page[at..]),
        None => page.replacen("</body>", &format!("{shim}</body>"), 1),
    }
}
