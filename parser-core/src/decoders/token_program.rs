//! SPL Token Program instruction decoder (discriminator-based).
//! Instruction discriminator: first byte only.

use solana_sdk::instruction::CompiledInstruction;

use crate::models::ParsedInstruction;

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
}
