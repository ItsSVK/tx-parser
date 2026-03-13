//! Reusable Solana transaction parser library.
//!
//! Exposes `parse_transaction` and `parse_transaction_with_rpc` for use by
//! API server, indexer, CLI, or analytics pipelines.

mod error;
mod models;
mod rpc;

pub use error::ParserError;
pub use models::{BalanceChange, ParsedInstruction, ParsedTransaction};

pub mod decoders;
pub mod parser;

use std::sync::LazyLock;

use decoders::DecoderRegistry;

/// Default RPC URL when not overridden by env.
// const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
const DEFAULT_RPC_URL: &str = "https://api.devnet.solana.com";

static DEFAULT_REGISTRY: LazyLock<DecoderRegistry> = LazyLock::new(DecoderRegistry::default);

/// Parse a transaction by signature using the default RPC URL (env `RPC_URL` or mainnet).
pub async fn parse_transaction(signature: &str) -> Result<ParsedTransaction, ParserError> {
    let rpc_url = std::env::var("RPC_URL").unwrap_or_else(|_| DEFAULT_RPC_URL.to_string());
    parse_transaction_with_rpc(signature, &rpc_url).await
}

/// Parse a transaction by signature using the given RPC URL (for indexer/CLI reuse).
pub async fn parse_transaction_with_rpc(
    signature: &str,
    rpc_url: &str,
) -> Result<ParsedTransaction, ParserError> {
    let sig = signature.trim();
    if sig.is_empty() {
        return Err(ParserError::InvalidSignature("signature is empty".into()));
    }
    if bs58::decode(sig).into_vec().is_err() {
        return Err(ParserError::InvalidSignature("invalid base58 signature".into()));
    }

    let fetched = rpc::fetch_transaction(sig, rpc_url).await?;
    let accounts = parser::resolve_accounts(&fetched)?;
    let balance_changes = parser::compute_balance_changes(&fetched, &accounts)?;
    let instruction_tree = parser::build_instruction_tree(&fetched)?;
    let instructions = parser::parse_instructions(&instruction_tree, &accounts, &DEFAULT_REGISTRY)?;

    let success = fetched.meta().status.is_ok();

    Ok(ParsedTransaction {
        signature: sig.to_string(),
        slot: fetched.slot(),
        block_time: fetched.block_time(),
        success,
        instructions,
        balance_changes,
    })
}
