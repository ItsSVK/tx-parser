//! Minimal end-to-end example: fetch a transaction from RPC and print its semantic events.
//!
//! Usage:
//!   export RPC_URL=https://my-rpc.example.com          # optional; defaults to mainnet-beta
//!   cargo run --example parse_core -- <base58-signature>

use parser_core::{parse_core, rpc::fetch_transaction};

const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";

#[tokio::main]
async fn main() {
    let signature = std::env::args()
        .nth(1)
        .expect("usage: parse_core <base58-signature>");

    let rpc_url = std::env::var("RPC_URL").unwrap_or_else(|_| DEFAULT_RPC_URL.to_string());

    println!("Fetching transaction {}...", signature);
    let fetched = fetch_transaction(&signature, &rpc_url)
        .await
        .unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(1);
        });

    println!("Parsing...");
    let parsed = parse_core(fetched.transaction(), fetched.meta()).unwrap_or_else(|e| {
        eprintln!("parse error: {}", e);
        std::process::exit(1);
    });

    let events_json = serde_json::to_string_pretty(&parsed.events).unwrap_or_else(|e| {
        eprintln!("serialization error: {}", e);
        std::process::exit(1);
    });

    println!("\nEvents ({} found):\n{}", parsed.events.len(), events_json);
}
