//! Parsed event model for indexer pipelines and Geyser streaming.
//! Decoders emit events alongside instructions, enabling downstream
//! consumers to react to semantic program actions without re-parsing data.

use serde::{Deserialize, Serialize};

/// A semantic event emitted by a decoded program instruction.
/// Programs can emit multiple events per instruction; these are collected
/// into ParsedTransaction.events for easy consumption by indexers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedEvent {
    /// Logical name for this event (e.g. "TokenTransfer", "SwapExecuted").
    pub event_type: String,
    /// Program that emitted this event (base58 pubkey).
    pub program: String,
    /// Resolved account addresses involved in this event.
    pub accounts: Vec<String>,
    /// Event-specific payload as structured JSON.
    pub data: serde_json::Value,
}
