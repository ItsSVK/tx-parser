//! Request/response types for POST /parse-tx.

use serde::{Deserialize, Serialize};

use parser_core::{BalanceChange, ParsedInstruction};

#[derive(Debug, Deserialize)]
pub struct ParseRequest {
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct ParseResponse {
    pub signature: String,
    pub slot: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_time: Option<i64>,
    pub success: bool,
    pub instructions: Vec<ParsedInstruction>,
    pub balance_changes: Vec<BalanceChange>,
}
