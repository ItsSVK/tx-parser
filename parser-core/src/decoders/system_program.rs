//! System Program (11111111111111111111111111111111) instruction decoder.
//! Instruction discriminator: first 4 bytes little-endian u32.

use solana_sdk::instruction::CompiledInstruction;

use crate::models::ParsedInstruction;

const SYSTEM_PROGRAM_ID: &str = "11111111111111111111111111111111";

const CREATE_ACCOUNT: u32 = 0;
const ASSIGN: u32 = 1;
const TRANSFER: u32 = 2;
const CREATE_ACCOUNT_WITH_SEED: u32 = 3;
const ADVANCE_NONCE_ACCOUNT: u32 = 4;
const WITHDRAW_NONCE_ACCOUNT: u32 = 5;
const INITIALIZE_NONCE_ACCOUNT: u32 = 6;
const AUTHORIZE_NONCE_ACCOUNT: u32 = 7;
const ALLOCATE: u32 = 8;
const ALLOCATE_WITH_SEED: u32 = 9;
const ASSIGN_WITH_SEED: u32 = 10;
const TRANSFER_WITH_SEED: u32 = 11;
const UPGRADE_NONCE_ACCOUNT: u32 = 12;

fn instruction_type(data: &[u8]) -> &'static str {
    if data.len() < 4 {
        return "Unknown";
    }
    let disc = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    match disc {
        CREATE_ACCOUNT => "CreateAccount",
        ASSIGN => "Assign",
        TRANSFER => "Transfer",
        CREATE_ACCOUNT_WITH_SEED => "CreateAccountWithSeed",
        ADVANCE_NONCE_ACCOUNT => "AdvanceNonceAccount",
        WITHDRAW_NONCE_ACCOUNT => "WithdrawNonceAccount",
        INITIALIZE_NONCE_ACCOUNT => "InitializeNonceAccount",
        AUTHORIZE_NONCE_ACCOUNT => "AuthorizeNonceAccount",
        ALLOCATE => "Allocate",
        ALLOCATE_WITH_SEED => "AllocateWithSeed",
        ASSIGN_WITH_SEED => "AssignWithSeed",
        TRANSFER_WITH_SEED => "TransferWithSeed",
        UPGRADE_NONCE_ACCOUNT => "UpgradeNonceAccount",
        _ => "Unknown",
    }
}

pub struct SystemProgramDecoder;

impl super::Decoder for SystemProgramDecoder {
    fn program_id(&self) -> &str {
        SYSTEM_PROGRAM_ID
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
            program: SYSTEM_PROGRAM_ID.to_string(),
            program_name: Some("system".to_string()),
            accounts: account_refs,
            instruction_type: instruction_type(&instruction.data).to_string(),
            data: None,
            inner: vec![],
        })
    }
}
