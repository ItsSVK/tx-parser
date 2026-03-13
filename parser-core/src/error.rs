//! Library error types for transaction parsing and RPC.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("invalid signature: {0}")]
    InvalidSignature(String),

    #[error("transaction not found")]
    TransactionNotFound,

    #[error("RPC error: {0}")]
    RpcError(#[from] anyhow::Error),

    #[error("decoding error: {0}")]
    DecodingError(String),
}
