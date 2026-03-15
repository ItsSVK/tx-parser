//! Reusable Solana transaction parser library.
//!
//! Exposes `parse_transaction` and `parse_transaction_with_rpc` for use by
//! API server, indexer, CLI, or analytics pipelines.

mod error;
mod models;
mod rpc;

pub use error::ParserError;
pub use models::{
    BalanceChange, ParsedInstruction, ParsedTransaction, TransactionMetadata,
    TransactionVersionValue,
};

pub mod decoders;
pub mod parser;

use std::sync::LazyLock;

use decoders::DecoderRegistry;
use rpc::fetch_transaction::FetchedTransaction;
use solana_sdk::transaction::TransactionVersion;

/// Default RPC URL when not overridden by env.
const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
// const DEFAULT_RPC_URL: &str = "https://api.devnet.solana.com";

static DEFAULT_REGISTRY: LazyLock<DecoderRegistry> = LazyLock::new(DecoderRegistry::default);
const COMPUTE_BUDGET_PROGRAM_ID: &str = "ComputeBudget111111111111111111111111111111";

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
        return Err(ParserError::InvalidSignature(
            "invalid base58 signature".into(),
        ));
    }

    let fetched = rpc::fetch_transaction(sig, rpc_url).await?;
    let accounts = parser::resolve_accounts(&fetched)?;
    let balance_changes = parser::compute_balance_changes(&fetched, &accounts)?;
    let instruction_tree = parser::build_instruction_tree(&fetched)?;
    let instructions = parser::parse_instructions(&instruction_tree, &accounts, &DEFAULT_REGISTRY)?;
    let transaction_metadata = build_transaction_metadata(&fetched, &accounts);

    let success = fetched.meta().status.is_ok();

    Ok(ParsedTransaction {
        signature: sig.to_string(),
        slot: fetched.slot(),
        block_time: fetched.block_time(),
        success,
        transaction_metadata,
        instructions,
        balance_changes,
    })
}

fn build_transaction_metadata(
    fetched: &FetchedTransaction,
    accounts: &[String],
) -> TransactionMetadata {
    TransactionMetadata {
        confirmation_status: "finalized".to_string(),
        confirmations: "max".to_string(),
        recent_blockhash: fetched.transaction().message.recent_blockhash().to_string(),
        fee_lamports: fetched.meta().fee,
        fee_sol: lamports_to_sol_string(fetched.meta().fee),
        compute_units_consumed: fetched.meta().compute_units_consumed,
        transaction_cost_units: fetched.cost_units(),
        reserved_compute_units: reserved_compute_units(fetched, accounts),
        transaction_version: transaction_version_value(fetched),
    }
}

fn transaction_version_value(fetched: &FetchedTransaction) -> TransactionVersionValue {
    match fetched.transaction().version() {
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

fn reserved_compute_units(fetched: &FetchedTransaction, accounts: &[String]) -> Option<u32> {
    let mut limit = None;

    for instruction in fetched.transaction().message.instructions() {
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
