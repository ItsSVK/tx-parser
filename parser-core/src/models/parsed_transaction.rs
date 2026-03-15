//! Parsed transaction model: signature, slot, instructions tree, and balance changes.

use serde::{Deserialize, Serialize};

use crate::models::parsed_instruction::ParsedInstruction;

/// SOL or token balance change for one account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceChange {
    /// Account address (base58).
    pub account: String,
    /// For SPL token changes, the mint address (base58).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Signed change string (e.g. "+50", "-20").
    pub change: String,
    /// Token decimals when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u8>,
}

/// Explorer-style metadata that complements the parsed instruction tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransactionMetadata {
    /// Commitment status used for the fetched transaction.
    pub confirmation_status: String,
    /// Display-oriented confirmations value ("max" for finalized transactions).
    pub confirmations: String,
    /// Recent blockhash recorded in the transaction message.
    pub recent_blockhash: String,
    /// Network fee charged in lamports.
    pub fee_lamports: u64,
    /// Network fee charged in SOL as a precise decimal string.
    pub fee_sol: String,
    /// Compute units consumed during execution when reported by RPC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compute_units_consumed: Option<u64>,
    /// Cost units reported by newer Solana RPC nodes when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_cost_units: Option<u64>,
    /// Reserved compute unit limit requested by the transaction when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserved_compute_units: Option<u32>,
    /// Version reported for the transaction.
    pub transaction_version: TransactionVersionValue,
}

/// Transaction version rendered the same way Solana RPC serializes it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum TransactionVersionValue {
    Legacy(String),
    Number(u8),
}

/// Full parsed transaction: metadata, instruction tree, and balance changes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTransaction {
    /// Transaction signature (base58).
    pub signature: String,
    /// Slot number.
    pub slot: u64,
    /// Block time (Unix timestamp); may be None.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_time: Option<i64>,
    /// Whether the transaction executed successfully.
    pub success: bool,
    /// Explorer-style transaction metadata not covered by the core fields above.
    pub transaction_metadata: TransactionMetadata,
    /// Top-level parsed instructions (with inner instructions preserved).
    pub instructions: Vec<ParsedInstruction>,
    /// SOL and token balance changes.
    pub balance_changes: Vec<BalanceChange>,
}
