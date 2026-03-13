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
    /// Top-level parsed instructions (with inner instructions preserved).
    pub instructions: Vec<ParsedInstruction>,
    /// SOL and token balance changes.
    pub balance_changes: Vec<BalanceChange>,
}
