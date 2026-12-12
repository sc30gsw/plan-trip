#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn request(addr: &str, head: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    write!(
        stream,
        "{head} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn binary_serves_the_api_from_the_configured_file() {
    let dir = std::env::temp_dir().join(format!("plan-trip-binary-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("trips.db");
    let mut child = Command::new(env!("CARGO_BIN_EXE_plan-trip-server"))
        .env("PLAN_TRIP_DB", &db)
        .env("PLAN_TRIP_ADDR", "127.0.0.1:0")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let server = Server(child);

    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let addr = line
        .trim()
        .strip_prefix("listening on http://")
        .expect("startup line")
        .to_owned();
    assert!(db.exists());

    let created = request(
        &addr,
        "POST /trips",
        r#"{"title":"京都","start_date":"2026-12-24","days":3}"#,
    );
    assert!(created.starts_with("HTTP/1.1 201"), "{created}");
    let got = request(&addr, "GET /trips/1", "");
    assert!(got.starts_with("HTTP/1.1 200"), "{got}");
    assert!(got.ends_with(r#""items":[]}"#), "{got}");

    drop(server);
    std::fs::remove_dir_all(&dir).unwrap();
}
