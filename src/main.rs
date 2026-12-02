use std::env;
use std::fs;
use std::net::UdpSocket;

fn main() {
    let cfg = env::args().nth(1).unwrap_or_else(|| "configs/registry.toml".to_string());
    match fs::read_to_string(&cfg) {
        Ok(text) => println!("Loaded {} ({} bytes)", cfg, text.len()),
        Err(e) => {
            eprintln!("Cannot read {}: {}", cfg, e);
            std::process::exit(1);
        }
    }
    let ipv6_ok = UdpSocket::bind("[::]:0").is_ok();
    println!("IPv6 socket bind available: {}", ipv6_ok);
}
