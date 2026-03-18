//! Associated Token Program decoder (Create / CreateIdempotent / RecoverNested).
//! Instruction discriminator: first byte only.

use solana_sdk::instruction::CompiledInstruction;

use crate::models::ParsedInstruction;

const ATA_PROGRAM_ID: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";

const CREATE: u8 = 0;
const CREATE_IDEMPOTENT: u8 = 1;
const RECOVER_NESTED: u8 = 2;

fn instruction_type(data: &[u8]) -> &'static str {
    if data.is_empty() {
        return "Unknown";
    }
    match data[0] {
        CREATE => "Create",
        CREATE_IDEMPOTENT => "CreateIdempotent",
        RECOVER_NESTED => "RecoverNested",
        _ => "Unknown",
    }
}

pub struct AtaProgramDecoder;

impl super::Decoder for AtaProgramDecoder {
    fn program_id(&self) -> &str {
        ATA_PROGRAM_ID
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
            program: ATA_PROGRAM_ID.to_string(),
            program_name: Some("spl-associated-token-account".to_string()),
            accounts: account_refs,
            instruction_type: instruction_type(&instruction.data).to_string(),
            data: None,
            inner: vec![],
        })
    }
}
