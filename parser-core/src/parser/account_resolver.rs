//! Account index resolution: combine message.account_keys() with meta.loaded_addresses
//! so that instruction account indices map to the full list. For V0 messages, append
//! loaded_addresses.writable then loaded_addresses.readonly (address lookup table results).

use solana_sdk::pubkey::Pubkey;
use solana_sdk::transaction::VersionedTransaction;
use solana_transaction_status::TransactionStatusMeta;

use crate::error::ParserError;

/// Resolve the full flat account list (base58 strings) for a transaction.
///
/// Order: static message account keys → loaded writable (ALT) → loaded readonly (ALT).
/// This matches the index space used by CompiledInstruction.program_id_index and .accounts.
pub fn resolve_accounts(
    tx: &VersionedTransaction,
    meta: &TransactionStatusMeta,
) -> Result<Vec<String>, ParserError> {
    let mut keys: Vec<Pubkey> = tx.message.static_account_keys().to_vec();
    keys.extend(meta.loaded_addresses.writable.iter().cloned());
    keys.extend(meta.loaded_addresses.readonly.iter().cloned());
    Ok(keys.into_iter().map(|k| k.to_string()).collect())
}
