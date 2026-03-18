//! Parsed transaction model: signature, slot, instructions tree, and balance changes.

use serde::{Deserialize, Serialize};

use crate::models::parsed_event::ParsedEvent;
use crate::models::parsed_instruction::ParsedInstruction;

/// SOL or token balance change for one account.
/// Token amounts use raw integer strings to avoid floating-point precision loss.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceChange {
    pub account: String,
    /// Mint pubkey for token changes; absent for SOL changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Signed raw amount change as an integer string (e.g. "+1000000", "-500").
    /// For SOL: lamports. For tokens: raw units (no decimal scaling applied).
    pub raw_amount: String,
    /// Decimal places for the token mint (absent for SOL changes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u8>,
    /// Human-readable decimal representation of the change (e.g. "+1.5", "-0.001").
    /// Computed from raw_amount and decimals; absent for SOL changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_amount: Option<String>,
}

/// Explorer-style metadata that complements the parsed instruction tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransactionMetadata {
    pub confirmation_status: String,
    pub confirmations: String,
    pub recent_blockhash: String,
    pub fee_lamports: u64,
    pub fee_sol: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compute_units_consumed: Option<u64>,
    /// Total transaction cost units (populated from RPC extras; None in core parse).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_cost_units: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserved_compute_units: Option<u32>,
    pub transaction_version: TransactionVersionValue,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum TransactionVersionValue {
    Legacy(String),
    Number(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTransaction {
    /// Base58 signature. Set to empty string when using parse_core directly;
    /// the RPC adapter fills this in from the fetched signature.
    pub signature: String,
    /// Slot number. Set to 0 when using parse_core directly.
    pub slot: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_time: Option<i64>,
    pub success: bool,
    pub transaction_metadata: TransactionMetadata,
    pub instructions: Vec<ParsedInstruction>,
    pub balance_changes: Vec<BalanceChange>,
    /// Events emitted by decoded program instructions.
    #[serde(default)]
    pub events: Vec<ParsedEvent>,
}
