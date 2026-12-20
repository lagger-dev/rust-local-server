use clap::Parser;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rust-local-server")]
struct Args {
    #[arg(short, long, default_value = "127.0.0.1")]
    host: String,

    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    #[arg(default_value = ".")]
    root: PathBuf,
}

fn serve(mut stream: TcpStream, root: &PathBuf) {
    let mut request = [0u8; 2048];
    let count = stream.read(&mut request).unwrap_or(0);
    let request = String::from_utf8_lossy(&request[..count]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let clean = path.trim_start_matches('/').replace("..", "");
    let file = if clean.is_empty() {
        root.join("index.html")
    } else {
        root.join(clean)
    };

    let (status, body) = if let Ok(data) = fs::read(&file) {
        ("200 OK", data)
    } else {
        ("404 Not Found", b"404 - Not found".to_vec())
    };

    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\nContent-Type: text/plain\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).ok();
    stream.write_all(&body).ok();
}

fn main() {
    let args = Args::parse();
    let address = format!("{}:{}", args.host, args.port);
    let listener = TcpListener::bind(&address)
        .unwrap_or_else(|error| panic!("Cannot bind {address}: {error}"));
    println!("Serving {} at http://{address}", args.root.display());

    for stream in listener.incoming().flatten() {
        serve(stream, &args.root);
    }
}
