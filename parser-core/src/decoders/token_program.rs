//! SPL Token Program instruction decoder (discriminator-based).
//! Instruction discriminator: first byte only.

use serde_json::json;
use solana_sdk::instruction::CompiledInstruction;

use crate::models::{ParsedEvent, ParsedInstruction};

const TOKEN_PROGRAM_ID: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

const INITIALIZE_MINT: u8 = 0;
const INITIALIZE_ACCOUNT: u8 = 1;
const INITIALIZE_MULTISIG: u8 = 2;
const TRANSFER: u8 = 3;
const APPROVE: u8 = 4;
const REVOKE: u8 = 5;
const SET_AUTHORITY: u8 = 6;
const MINT_TO: u8 = 7;
const BURN: u8 = 8;
const CLOSE_ACCOUNT: u8 = 9;
const FREEZE_ACCOUNT: u8 = 10;
const THAW_ACCOUNT: u8 = 11;
const TRANSFER_CHECKED: u8 = 12;
const APPROVE_CHECKED: u8 = 13;
const MINT_TO_CHECKED: u8 = 14;
const BURN_CHECKED: u8 = 15;
const INITIALIZE_ACCOUNT2: u8 = 16;
const SYNC_NATIVE: u8 = 17;
const INITIALIZE_ACCOUNT3: u8 = 18;
const INITIALIZE_MULTISIG2: u8 = 19;
const INITIALIZE_MINT2: u8 = 20;
const GET_ACCOUNT_DATA_SIZE: u8 = 21;
const INITIALIZE_IMMUTABLE_OWNER: u8 = 22;
const AMOUNT_TO_UI_AMOUNT: u8 = 23;
const UI_AMOUNT_TO_AMOUNT: u8 = 24;

fn instruction_type(data: &[u8]) -> &'static str {
    if data.is_empty() {
        return "Unknown";
    }
    match data[0] {
        INITIALIZE_MINT => "InitializeMint",
        INITIALIZE_ACCOUNT => "InitializeAccount",
        INITIALIZE_MULTISIG => "InitializeMultisig",
        TRANSFER => "Transfer",
        APPROVE => "Approve",
        REVOKE => "Revoke",
        SET_AUTHORITY => "SetAuthority",
        MINT_TO => "MintTo",
        BURN => "Burn",
        CLOSE_ACCOUNT => "CloseAccount",
        FREEZE_ACCOUNT => "FreezeAccount",
        THAW_ACCOUNT => "ThawAccount",
        TRANSFER_CHECKED => "TransferChecked",
        APPROVE_CHECKED => "ApproveChecked",
        MINT_TO_CHECKED => "MintToChecked",
        BURN_CHECKED => "BurnChecked",
        INITIALIZE_ACCOUNT2 => "InitializeAccount2",
        SYNC_NATIVE => "SyncNative",
        INITIALIZE_ACCOUNT3 => "InitializeAccount3",
        INITIALIZE_MULTISIG2 => "InitializeMultisig2",
        INITIALIZE_MINT2 => "InitializeMint2",
        GET_ACCOUNT_DATA_SIZE => "GetAccountDataSize",
        INITIALIZE_IMMUTABLE_OWNER => "InitializeImmutableOwner",
        AMOUNT_TO_UI_AMOUNT => "AmountToUiAmount",
        UI_AMOUNT_TO_AMOUNT => "UiAmountToAmount",
        _ => "Unknown",
    }
}

pub struct TokenProgramDecoder;

impl super::Decoder for TokenProgramDecoder {
    fn program_id(&self) -> &str {
        TOKEN_PROGRAM_ID
    }

    fn decode_instruction(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction> {
        let account_refs: Vec<String> = instruction
            .accounts
            .iter()
            .filter_map(|&i| accounts.get(i as usize).cloned())
            .collect();
        Some(ParsedInstruction {
            program: TOKEN_PROGRAM_ID.to_string(),
            program_name: Some("spl-token".to_string()),
            accounts: account_refs,
            instruction_type: instruction_type(&instruction.data).to_string(),
            data: None,
            inner: vec![],
        })
    }

    fn decode_event(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedEvent> {
        let data = &instruction.data;
        if data.is_empty() {
            return None;
        }

        let account_refs: Vec<String> = instruction
            .accounts
            .iter()
            .filter_map(|&i| accounts.get(i as usize).cloned())
            .collect();

        match data[0] {
            TRANSFER => {
                if data.len() < 9 {
                    return None;
                }
                let amount = u64::from_le_bytes(data[1..9].try_into().ok()?);
                let source = account_refs.get(0)?.clone();
                let destination = account_refs.get(1)?.clone();
                let authority = account_refs.get(2)?.clone();
                Some(ParsedEvent {
                    event_type: "TokenTransfer".to_string(),
                    program: TOKEN_PROGRAM_ID.to_string(),
                    accounts: account_refs,
                    asset_type: Some("TOKEN".to_string()),
                    mint: None,
                    decimals: None,
                    data: json!({
                        "source": source,
                        "destination": destination,
                        "authority": authority,
                        "amount": amount.to_string(),
                        "decimals": null
                    }),
                })
            }
            TRANSFER_CHECKED => {
                if data.len() < 10 {
                    return None;
                }
                let amount = u64::from_le_bytes(data[1..9].try_into().ok()?);
                let decimals = data[9];
                let source = account_refs.get(0)?.clone();
                let mint = account_refs.get(1)?.clone();
                let destination = account_refs.get(2)?.clone();
                let authority = account_refs.get(3)?.clone();
                Some(ParsedEvent {
                    event_type: "TokenTransfer".to_string(),
                    program: TOKEN_PROGRAM_ID.to_string(),
                    accounts: account_refs,
                    asset_type: Some("TOKEN".to_string()),
                    mint: Some(mint.clone()),
                    decimals: Some(decimals),
                    data: json!({
                        "source": source,
                        "destination": destination,
                        "mint": mint,
                        "authority": authority,
                        "amount": amount.to_string(),
                        "decimals": decimals
                    }),
                })
            }
            MINT_TO | MINT_TO_CHECKED => {
                if data.len() < 9 {
                    return None;
                }
                let amount = u64::from_le_bytes(data[1..9].try_into().ok()?);
                let mint = account_refs.get(0)?.clone();
                let destination = account_refs.get(1)?.clone();
                let authority = account_refs.get(2)?.clone();
                Some(ParsedEvent {
                    event_type: "TokenMint".to_string(),
                    program: TOKEN_PROGRAM_ID.to_string(),
                    accounts: account_refs,
                    asset_type: Some("TOKEN".to_string()),
                    mint: Some(mint.clone()),
                    decimals: None,
                    data: json!({
                        "mint": mint,
                        "destination": destination,
                        "authority": authority,
                        "amount": amount.to_string(),
                        "decimals": null
                    }),
                })
            }
            BURN | BURN_CHECKED => {
                if data.len() < 9 {
                    return None;
                }
                let amount = u64::from_le_bytes(data[1..9].try_into().ok()?);
                let source = account_refs.get(0)?.clone();
                let mint = account_refs.get(1)?.clone();
                let authority = account_refs.get(2)?.clone();
                Some(ParsedEvent {
                    event_type: "TokenBurn".to_string(),
                    program: TOKEN_PROGRAM_ID.to_string(),
                    accounts: account_refs,
                    asset_type: Some("TOKEN".to_string()),
                    mint: Some(mint.clone()),
                    decimals: None,
                    data: json!({
                        "source": source,
                        "mint": mint,
                        "authority": authority,
                        "amount": amount.to_string(),
                        "decimals": null
                    }),
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoders::Decoder;

    fn make_accounts() -> Vec<String> {
        vec![
            "SRC111111111111111111111111111111111111111111".to_string(),
            "DST111111111111111111111111111111111111111111".to_string(),
            "AUTH11111111111111111111111111111111111111111".to_string(),
            "MINT11111111111111111111111111111111111111111".to_string(),
        ]
    }

    fn make_instruction(discriminator: u8, amount: u64, extra: &[u8]) -> CompiledInstruction {
        let mut data = vec![discriminator];
        data.extend_from_slice(&amount.to_le_bytes());
        data.extend_from_slice(extra);
        CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1, 2, 3],
            data,
        }
    }

    #[test]
    fn test_transfer_emits_token_transfer_event() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(TRANSFER, 500_000, &[]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenTransfer");
        assert_eq!(event.data["amount"], "500000");
        assert_eq!(event.data["source"], accounts[0]);
        assert_eq!(event.data["destination"], accounts[1]);
        assert_eq!(event.data["authority"], accounts[2]);
    }

    #[test]
    fn test_transfer_checked_emits_token_transfer_with_decimals() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(TRANSFER_CHECKED, 1_000_000, &[6u8]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenTransfer");
        assert_eq!(event.data["amount"], "1000000");
        assert_eq!(event.data["decimals"], 6);
        assert_eq!(event.data["mint"], accounts[1]);
        assert_eq!(event.data["destination"], accounts[2]);
    }

    #[test]
    fn test_mint_to_emits_token_mint_event() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(MINT_TO, 250, &[]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenMint");
        assert_eq!(event.data["amount"], "250");
    }

    #[test]
    fn test_mint_to_checked_emits_token_mint_event() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(MINT_TO_CHECKED, 999, &[9u8]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenMint");
        assert_eq!(event.data["amount"], "999");
    }

    #[test]
    fn test_burn_emits_token_burn_event() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(BURN, 100, &[]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenBurn");
        assert_eq!(event.data["amount"], "100");
    }

    #[test]
    fn test_burn_checked_emits_token_burn_event() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(BURN_CHECKED, 42, &[6u8]);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "TokenBurn");
        assert_eq!(event.data["amount"], "42");
    }

    #[test]
    fn test_empty_data_returns_none() {
        let decoder = TokenProgramDecoder;
        let ix = CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1, 2],
            data: vec![],
        };
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }

    #[test]
    fn test_transfer_truncated_data_returns_none() {
        let decoder = TokenProgramDecoder;
        // Only discriminator byte, no amount bytes
        let ix = CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1, 2],
            data: vec![TRANSFER],
        };
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }

    #[test]
    fn test_unknown_discriminator_returns_none() {
        let decoder = TokenProgramDecoder;
        let ix = make_instruction(APPROVE, 0, &[]);
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }
}
