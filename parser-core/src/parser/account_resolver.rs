//! Account index resolution: combine message.account_keys() with meta.loaded_addresses
//! so that instruction account indices map to the full list. For V0 messages, append
//! loaded_addresses.writable then loaded_addresses.readonly (address lookup table results).

use solana_sdk::pubkey::Pubkey;

use crate::error::ParserError;
use crate::rpc::fetch_transaction::FetchedTransaction;

/// Resolve full account list (base58 strings) for the transaction.
/// Order: message account keys, then loaded writable, then loaded readonly.
pub fn resolve_accounts(fetched: &FetchedTransaction) -> Result<Vec<String>, ParserError> {
    let message = &fetched.transaction().message;
    let meta = fetched.meta();
    let mut keys: Vec<Pubkey> = message.static_account_keys().to_vec();
    let loaded = &meta.loaded_addresses;
    keys.extend(loaded.writable.iter().cloned());
    keys.extend(loaded.readonly.iter().cloned());
    Ok(keys.into_iter().map(|k| k.to_string()).collect())
}
