//! Fetch transaction from Solana RPC via getTransaction (Base64 encoding).
//! Decodes to VersionedTransaction and builds a wrapper with slot, block_time, and meta.

use serde::Deserialize;
use serde_json::json;
use serde_json::Value;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_client::rpc_request::RpcRequest;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::signature::Signature;
use solana_sdk::transaction::VersionedTransaction;
use solana_transaction_status::EncodedTransaction;
use solana_transaction_status::TransactionStatusMeta;
use solana_transaction_status::UiInnerInstructions;
use solana_transaction_status::UiInstruction;
use solana_transaction_status::UiLoadedAddresses;
use solana_transaction_status::UiTransactionStatusMeta;

use crate::error::ParserError;

/// Decoded transaction with slot, block_time, and status meta for parsing.
pub struct FetchedTransaction {
    pub signature: String,
    pub transaction: VersionedTransaction,
    pub slot: u64,
    pub block_time: Option<i64>,
    pub meta: TransactionStatusMeta,
    pub cost_units: Option<u64>,
}

impl FetchedTransaction {
    pub fn transaction(&self) -> &VersionedTransaction {
        &self.transaction
    }

    pub fn meta(&self) -> &TransactionStatusMeta {
        &self.meta
    }

    pub fn slot(&self) -> u64 {
        self.slot
    }

    pub fn block_time(&self) -> Option<i64> {
        self.block_time
    }

    pub fn cost_units(&self) -> Option<u64> {
        self.cost_units
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEncodedConfirmedTransactionWithStatusMeta {
    slot: u64,
    transaction: EncodedTransaction,
    meta: Option<Value>,
    block_time: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTransactionMetaExtras {
    #[serde(default)]
    cost_units: Option<u64>,
}

/// Fetch transaction by signature and decode to FetchedTransaction.
pub async fn fetch_transaction(
    signature: &str,
    rpc_url: &str,
) -> Result<FetchedTransaction, ParserError> {
    let client = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::finalized());

    let config = solana_client::rpc_config::RpcTransactionConfig {
        encoding: Some(solana_transaction_status::UiTransactionEncoding::Base64),
        commitment: Some(client.commitment().into()),
        max_supported_transaction_version: Some(0),
    };

    let sig = signature
        .parse::<Signature>()
        .map_err(|e| ParserError::InvalidSignature(e.to_string()))?;

    let raw_value: Value = client
        .send(RpcRequest::GetTransaction, json!([sig.to_string(), config]))
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("not found") || msg.contains("could not find") {
                ParserError::TransactionNotFound
            } else {
                ParserError::RpcError(anyhow::anyhow!("RPC error: {}", e))
            }
        })?;

    if raw_value.is_null() {
        return Err(ParserError::TransactionNotFound);
    }

    let RawEncodedConfirmedTransactionWithStatusMeta {
        slot,
        transaction,
        meta,
        block_time,
    } = serde_json::from_value(raw_value).map_err(|e| {
        ParserError::DecodingError(format!("transaction response deserialize: {}", e))
    })?;

    let meta_value =
        meta.ok_or_else(|| ParserError::DecodingError("transaction meta is missing".into()))?;
    let meta_extras: RawTransactionMetaExtras = serde_json::from_value(meta_value.clone())
        .map_err(|e| {
            ParserError::DecodingError(format!("transaction meta extras deserialize: {}", e))
        })?;
    let ui_meta: UiTransactionStatusMeta = serde_json::from_value(meta_value)
        .map_err(|e| ParserError::DecodingError(format!("transaction meta deserialize: {}", e)))?;

    let transaction = decode_transaction(&transaction)?;
    let account_keys = build_account_keys(&transaction.message, &ui_meta);
    let meta = ui_meta_to_transaction_status_meta(ui_meta, &account_keys)?;

    Ok(FetchedTransaction {
        signature: signature.to_string(),
        transaction,
        slot,
        block_time,
        meta,
        cost_units: meta_extras.cost_units,
    })
}

/// Build full account key list: message.account_keys() then loaded_addresses (writable, readonly).
fn build_account_keys(
    message: &solana_sdk::message::VersionedMessage,
    ui_meta: &UiTransactionStatusMeta,
) -> Vec<solana_sdk::pubkey::Pubkey> {
    use solana_transaction_status::option_serializer::OptionSerializer;

    let mut keys: Vec<solana_sdk::pubkey::Pubkey> =
        message.static_account_keys().iter().cloned().collect();
    if let Some(UiLoadedAddresses { writable, readonly }) =
        OptionSerializer::from(ui_meta.loaded_addresses.clone()).into()
    {
        for s in writable {
            if let Ok(pk) = s.parse() {
                keys.push(pk);
            }
        }
        for s in readonly {
            if let Ok(pk) = s.parse() {
                keys.push(pk);
            }
        }
    }
    keys
}

fn decode_transaction(encoded: &EncodedTransaction) -> Result<VersionedTransaction, ParserError> {
    let (base64_str, _encoding) = match encoded {
        EncodedTransaction::Binary(s, _enc) => (s.as_str(), ()),
        _ => {
            return Err(ParserError::DecodingError(
                "expected Base64 transaction encoding".into(),
            ))
        }
    };

    let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, base64_str)
        .map_err(|e| ParserError::DecodingError(format!("base64 decode: {}", e)))?;

    let transaction: VersionedTransaction = bincode::deserialize(&bytes)
        .map_err(|e| ParserError::DecodingError(format!("transaction deserialize: {}", e)))?;

    Ok(transaction)
}

/// Convert RPC UI meta to TransactionStatusMeta for use in parser.
/// Requires account_keys to resolve PartiallyDecoded inner instructions.
fn ui_meta_to_transaction_status_meta(
    ui: UiTransactionStatusMeta,
    account_keys: &[solana_sdk::pubkey::Pubkey],
) -> Result<TransactionStatusMeta, ParserError> {
    use solana_sdk::message::v0::LoadedAddresses;
    use solana_transaction_status::option_serializer::OptionSerializer;
    use solana_transaction_status::InnerInstruction;
    use solana_transaction_status::InnerInstructions;

    let loaded_addresses = match OptionSerializer::from(ui.loaded_addresses).into() {
        Some(UiLoadedAddresses { writable, readonly }) => {
            let writable = writable
                .into_iter()
                .filter_map(|s| s.parse().ok())
                .collect();
            let readonly = readonly
                .into_iter()
                .filter_map(|s| s.parse().ok())
                .collect();
            LoadedAddresses { writable, readonly }
        }
        None => LoadedAddresses::default(),
    };

    let inner_instructions: Option<Vec<InnerInstructions>> =
        <Option<Vec<UiInnerInstructions>> as From<OptionSerializer<Vec<UiInnerInstructions>>>>::from(
            OptionSerializer::from(ui.inner_instructions),
        )
            .map(|ui_inners| {
                ui_inners
                    .into_iter()
                    .map(|ui_inner| {
                        let instructions = ui_inner
                            .instructions
                            .into_iter()
                            .filter_map(|ui_ix| {
                                ui_instruction_to_compiled(ui_ix, account_keys)
                                    .map(|instruction| InnerInstruction {
                                        instruction,
                                        stack_height: None,
                                    })
                            })
                            .collect();
                        InnerInstructions {
                            index: ui_inner.index,
                            instructions,
                        }
                    })
                    .filter(|i| !i.instructions.is_empty())
                    .collect()
            })
            .filter(|v: &Vec<InnerInstructions>| !v.is_empty());

    let pre_token_balances: Option<Vec<solana_transaction_status::UiTransactionTokenBalance>> =
        OptionSerializer::from(ui.pre_token_balances).into();
    let post_token_balances: Option<Vec<solana_transaction_status::UiTransactionTokenBalance>> =
        OptionSerializer::from(ui.post_token_balances).into();
    let pre_token_balances = pre_token_balances.map(|v| {
        v.into_iter()
            .map(|b| {
                let owner: Option<String> = OptionSerializer::from(b.owner).into();
                let program_id: Option<String> = OptionSerializer::from(b.program_id).into();
                solana_transaction_status::TransactionTokenBalance {
                    account_index: b.account_index,
                    mint: b.mint,
                    ui_token_amount: b.ui_token_amount,
                    owner: owner.unwrap_or_default(),
                    program_id: program_id.unwrap_or_default(),
                }
            })
            .collect()
    });
    let post_token_balances = post_token_balances.map(|v| {
        v.into_iter()
            .map(|b| {
                let owner: Option<String> = OptionSerializer::from(b.owner).into();
                let program_id: Option<String> = OptionSerializer::from(b.program_id).into();
                solana_transaction_status::TransactionTokenBalance {
                    account_index: b.account_index,
                    mint: b.mint,
                    ui_token_amount: b.ui_token_amount,
                    owner: owner.unwrap_or_default(),
                    program_id: program_id.unwrap_or_default(),
                }
            })
            .collect()
    });

    Ok(TransactionStatusMeta {
        status: ui.status,
        fee: ui.fee,
        pre_balances: ui.pre_balances,
        post_balances: ui.post_balances,
        inner_instructions,
        log_messages: OptionSerializer::from(ui.log_messages).into(),
        pre_token_balances,
        post_token_balances,
        rewards: OptionSerializer::from(ui.rewards).into(),
        loaded_addresses,
        return_data: None,
        compute_units_consumed: OptionSerializer::from(ui.compute_units_consumed).into(),
    })
}

fn ui_instruction_to_compiled(
    ui_ix: UiInstruction,
    account_keys: &[solana_sdk::pubkey::Pubkey],
) -> Option<solana_sdk::instruction::CompiledInstruction> {
    use solana_sdk::instruction::CompiledInstruction;
    use solana_transaction_status::UiCompiledInstruction;
    use solana_transaction_status::UiPartiallyDecodedInstruction;

    match ui_ix {
        UiInstruction::Compiled(UiCompiledInstruction {
            program_id_index,
            accounts,
            data,
            ..
        }) => {
            let data = bs58::decode(data).into_vec().ok()?;
            Some(CompiledInstruction {
                program_id_index,
                accounts,
                data,
            })
        }
        UiInstruction::Parsed(
            solana_transaction_status::UiParsedInstruction::PartiallyDecoded(
                UiPartiallyDecodedInstruction {
                    program_id,
                    accounts: account_strs,
                    data,
                    ..
                },
            ),
        ) => {
            let program_id = program_id.parse().ok()?;
            let program_id_index = account_keys.iter().position(|k| *k == program_id)? as u8;
            let accounts: Vec<u8> = account_strs
                .iter()
                .filter_map(|s| {
                    let pk = s.parse().ok()?;
                    account_keys.iter().position(|k| *k == pk).map(|i| i as u8)
                })
                .collect();
            let data = bs58::decode(data).into_vec().ok()?;
            Some(CompiledInstruction {
                program_id_index,
                accounts,
                data,
            })
        }
        _ => None,
    }
}
