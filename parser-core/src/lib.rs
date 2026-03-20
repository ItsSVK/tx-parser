//! Reusable Solana transaction parser library.
//!
//! # Core API
//!
//! `parse_core` is the pure parsing engine. It takes a decoded `VersionedTransaction`
//! and `TransactionStatusMeta` (available from Geyser/Yellowstone or RPC) and returns
//! a fully structured `ParsedTransaction`. No RPC, no JSON parsing, no async.
//!
//! ```ignore
//! let parsed = parse_core(&tx, &meta)?;
//! ```
//!
//! # RPC Adapters
//!
//! `parse_transaction` and `parse_transaction_with_rpc` are thin adapters that fetch
//! the transaction via Solana RPC and delegate all parsing to `parse_core`.

mod error;
mod models;
pub mod rpc;

pub use error::ParserError;
pub use models::{
    BalanceChange, ParsedEvent, ParsedInstruction, ParsedTransaction, TransactionMetadata,
    TransactionVersionValue,
};

pub mod decoders;
pub mod parser;

use std::sync::LazyLock;

use decoders::DecoderRegistry;
use solana_sdk::transaction::{TransactionVersion, VersionedTransaction};
use solana_transaction_status::TransactionStatusMeta;

/// Default RPC URL when not overridden by env.
const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";

static DEFAULT_REGISTRY: LazyLock<DecoderRegistry> = LazyLock::new(DecoderRegistry::default);

const COMPUTE_BUDGET_PROGRAM_ID: &str = "ComputeBudget111111111111111111111111111111";

// ── Core parsing API ─────────────────────────────────────────────────────────

/// Pure core parser: produce a `ParsedTransaction` from native Solana types.
///
/// This function contains **all** parsing logic and has **no** dependency on RPC,
/// JSON, or any transport layer. It is safe to call from Geyser/Yellowstone stream
/// handlers, indexer pipelines, or unit tests.
///
/// The returned `ParsedTransaction` will have:
/// - `signature`: empty string — set by the caller (RPC adapter or Geyser handler)
/// - `slot`: 0 — set by the caller
/// - `block_time`: None — set by the caller
/// - `transaction_metadata.transaction_cost_units`: None (RPC-only field)
///
/// All other fields are derived entirely from `tx` and `meta`.
pub fn parse_core(
    tx: &VersionedTransaction,
    meta: &TransactionStatusMeta,
) -> Result<ParsedTransaction, ParserError> {
    let accounts = parser::resolve_accounts(tx, meta)?;
    let balance_changes = parser::compute_balance_changes(meta, &accounts)?;
    let instruction_tree = parser::build_instruction_tree(tx, meta)?;
    let (instructions, events) =
        parser::parse_instructions(&instruction_tree, &accounts, &DEFAULT_REGISTRY, &balance_changes)?;
    let transaction_metadata = build_transaction_metadata_core(tx, meta, &accounts);
    let success = meta.status.is_ok();

    Ok(ParsedTransaction {
        signature: String::new(),
        slot: 0,
        block_time: None,
        success,
        transaction_metadata,
        instructions,
        balance_changes,
        events,
    })
}

// ── RPC adapters ─────────────────────────────────────────────────────────────

/// Fetch and parse a transaction by signature using the default RPC URL.
///
/// The RPC URL is read from the `RPC_URL` environment variable; falls back to
/// mainnet-beta if the variable is not set.
pub async fn parse_transaction(signature: &str) -> Result<ParsedTransaction, ParserError> {
    let rpc_url = std::env::var("RPC_URL").unwrap_or_else(|_| DEFAULT_RPC_URL.to_string());
    parse_transaction_with_rpc(signature, &rpc_url).await
}

/// Fetch and parse a transaction by signature using an explicit RPC URL.
///
/// This function is a thin adapter: it fetches the raw transaction data via RPC
/// and delegates all parsing to `parse_core`. No parsing logic lives here.
pub async fn parse_transaction_with_rpc(
    signature: &str,
    rpc_url: &str,
) -> Result<ParsedTransaction, ParserError> {
    let sig = signature.trim();
    if sig.is_empty() {
        return Err(ParserError::InvalidSignature("signature is empty".into()));
    }
    if bs58::decode(sig).into_vec().is_err() {
        return Err(ParserError::InvalidSignature(
            "invalid base58 signature".into(),
        ));
    }

    let fetched = rpc::fetch_transaction(sig, rpc_url).await?;

    let mut parsed = parse_core(fetched.transaction(), fetched.meta())?;

    // Enrich with RPC-specific context that parse_core cannot derive.
    parsed.signature = sig.to_string();
    parsed.slot = fetched.slot();
    parsed.block_time = fetched.block_time();
    parsed.transaction_metadata.transaction_cost_units = fetched.cost_units();

    Ok(parsed)
}

// ── Private helpers ───────────────────────────────────────────────────────────

fn build_transaction_metadata_core(
    tx: &VersionedTransaction,
    meta: &TransactionStatusMeta,
    accounts: &[String],
) -> TransactionMetadata {
    TransactionMetadata {
        // These two fields are RPC/confirmation-context values.
        // parse_core uses sensible defaults; adapters may override if needed.
        confirmation_status: "finalized".to_string(),
        confirmations: "max".to_string(),
        recent_blockhash: tx.message.recent_blockhash().to_string(),
        fee_lamports: meta.fee,
        fee_sol: lamports_to_sol_string(meta.fee),
        compute_units_consumed: meta.compute_units_consumed,
        transaction_cost_units: None,
        reserved_compute_units: reserved_compute_units_from_tx(tx, accounts),
        transaction_version: transaction_version_value(tx),
    }
}

fn transaction_version_value(tx: &VersionedTransaction) -> TransactionVersionValue {
    match tx.version() {
        TransactionVersion::Legacy(_) => TransactionVersionValue::Legacy("legacy".to_string()),
        TransactionVersion::Number(version) => TransactionVersionValue::Number(version),
    }
}

fn lamports_to_sol_string(lamports: u64) -> String {
    let whole = lamports / 1_000_000_000;
    let fractional = lamports % 1_000_000_000;

    if fractional == 0 {
        return whole.to_string();
    }

    let mut value = format!("{whole}.{fractional:09}");
    while value.ends_with('0') {
        value.pop();
    }
    value
}

fn reserved_compute_units_from_tx(tx: &VersionedTransaction, accounts: &[String]) -> Option<u32> {
    let mut limit = None;

    for instruction in tx.message.instructions() {
        let Some(program) = accounts.get(instruction.program_id_index as usize) else {
            continue;
        };
        if program != COMPUTE_BUDGET_PROGRAM_ID {
            continue;
        }
        if let Some(units) = decode_compute_unit_limit(&instruction.data) {
            limit = Some(units);
        }
    }

    limit
}

fn decode_compute_unit_limit(data: &[u8]) -> Option<u32> {
    const SET_COMPUTE_UNIT_LIMIT: u8 = 2;

    if data.first().copied()? != SET_COMPUTE_UNIT_LIMIT || data.len() < 5 {
        return None;
    }

    Some(u32::from_le_bytes(data[1..5].try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::{decode_compute_unit_limit, lamports_to_sol_string};

    #[test]
    fn formats_lamports_as_trimmed_sol_decimal() {
        assert_eq!(lamports_to_sol_string(14_110), "0.00001411");
        assert_eq!(lamports_to_sol_string(1_000_000_000), "1");
        assert_eq!(lamports_to_sol_string(1_500_000_000), "1.5");
    }

    #[test]
    fn decodes_compute_unit_limit_instruction_payload() {
        let mut data = vec![2];
        data.extend_from_slice(&350_001u32.to_le_bytes());

        assert_eq!(decode_compute_unit_limit(&data), Some(350_001));
        assert_eq!(
            decode_compute_unit_limit(&[3, 1, 2, 3, 4, 5, 6, 7, 8]),
            None
        );
    }
}
