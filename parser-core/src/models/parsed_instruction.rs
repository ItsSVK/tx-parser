//! Parsed instruction model preserving the instruction tree (outer + inner / CPI).
//! Inner instructions are cross-program invocations (CPIs) executed by programs during the transaction.

use serde::{Deserialize, Serialize};

/// A single decoded instruction with optional nested inner instructions (CPIs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedInstruction {
    /// Program id (base58) that executed this instruction.
    pub program: String,
    /// Resolved account addresses (base58) in order passed to the program.
    pub accounts: Vec<String>,
    /// Human-readable instruction variant (e.g. "Transfer", "CreateAccount").
    pub instruction_type: String,
    /// Raw instruction data for unknown decoders (e.g. base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Inner instructions (CPIs) invoked by this instruction.
    #[serde(default)]
    pub inner: Vec<ParsedInstruction>,
}
