//! Handler for POST /parse-tx: validate signature, call parser, map errors to HTTP.

use axum::{extract::Json, http::StatusCode, response::IntoResponse};
use parser_core::{parse_transaction, ParserError};
use serde::Serialize;

use crate::routes::parse_tx::{ParseRequest, ParseResponse};

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    message: String,
}

pub async fn parse_handler(Json(body): Json<ParseRequest>) -> impl IntoResponse {
    let sig = body.signature.trim();
    if sig.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: "invalid_signature".into(),
                message: "signature is required".into(),
            }),
        )
            .into_response();
    }
    if sig.len() > 200 || bs58::decode(sig).into_vec().is_err() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: "invalid_signature".into(),
                message: "invalid base58 signature".into(),
            }),
        )
            .into_response();
    }

    match parse_transaction(sig).await {
        Ok(parsed) => (
            StatusCode::OK,
            Json(ParseResponse {
                signature: parsed.signature,
                slot: parsed.slot,
                block_time: parsed.block_time,
                success: parsed.success,
                transaction_metadata: parsed.transaction_metadata,
                instructions: parsed.instructions,
                balance_changes: parsed.balance_changes,
                events: parsed.events,
            }),
        )
            .into_response(),
        Err(e) => {
            let (status, error) = match &e {
                ParserError::InvalidSignature(_) => (StatusCode::BAD_REQUEST, "invalid_signature"),
                ParserError::TransactionNotFound => {
                    (StatusCode::NOT_FOUND, "transaction_not_found")
                }
                ParserError::RpcError(_) => (StatusCode::BAD_GATEWAY, "rpc_error"),
                ParserError::DecodingError(_) => {
                    (StatusCode::UNPROCESSABLE_ENTITY, "decoding_error")
                }
            };
            (
                status,
                Json(ErrorBody {
                    error: error.to_string(),
                    message: e.to_string(),
                }),
            )
                .into_response()
        }
    }
}
