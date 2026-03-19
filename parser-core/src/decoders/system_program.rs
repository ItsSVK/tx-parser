//! System Program (11111111111111111111111111111111) instruction decoder.
//! Instruction discriminator: first 4 bytes little-endian u32.

use serde_json::json;
use solana_sdk::instruction::CompiledInstruction;

use crate::models::{ParsedEvent, ParsedInstruction};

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

    fn decode_event(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedEvent> {
        let data = &instruction.data;
        if data.len() < 4 {
            return None;
        }
        let disc = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        if disc != TRANSFER {
            return None;
        }
        if data.len() < 12 {
            return None;
        }
        let lamports = u64::from_le_bytes(data[4..12].try_into().ok()?);
        let account_refs: Vec<String> = instruction
            .accounts
            .iter()
            .filter_map(|&i| accounts.get(i as usize).cloned())
            .collect();
        let from = account_refs.get(0)?.clone();
        let to = account_refs.get(1)?.clone();
        Some(ParsedEvent {
            event_type: "NativeTransfer".to_string(),
            program: SYSTEM_PROGRAM_ID.to_string(),
            accounts: account_refs,
            asset_type: Some("SOL".to_string()),
            mint: None,
            decimals: Some(9),
            data: json!({
                "from": from,
                "to": to,
                "lamports": lamports.to_string(),
                "decimals": 9
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoders::Decoder;

    fn make_transfer_instruction(lamports: u64) -> CompiledInstruction {
        let mut data = Vec::with_capacity(12);
        data.extend_from_slice(&(TRANSFER as u32).to_le_bytes());
        data.extend_from_slice(&lamports.to_le_bytes());
        CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1],
            data,
        }
    }

    fn make_accounts() -> Vec<String> {
        vec![
            "FROM11111111111111111111111111111111111111111".to_string(),
            "TO111111111111111111111111111111111111111111".to_string(),
        ]
    }

    #[test]
    fn test_transfer_emits_native_transfer_event() {
        let decoder = SystemProgramDecoder;
        let ix = make_transfer_instruction(1_000_000_000);
        let accounts = make_accounts();
        let event = decoder.decode_event(&ix, &accounts).expect("event expected");
        assert_eq!(event.event_type, "NativeTransfer");
        assert_eq!(event.data["lamports"], "1000000000");
        assert_eq!(event.data["from"], accounts[0]);
        assert_eq!(event.data["to"], accounts[1]);
    }

    #[test]
    fn test_non_transfer_returns_none() {
        let decoder = SystemProgramDecoder;
        // CreateAccount discriminator = 0
        let mut data = Vec::with_capacity(12);
        data.extend_from_slice(&(CREATE_ACCOUNT as u32).to_le_bytes());
        data.extend_from_slice(&500_u64.to_le_bytes());
        let ix = CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1],
            data,
        };
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }

    #[test]
    fn test_truncated_data_returns_none() {
        let decoder = SystemProgramDecoder;
        // Only 4 bytes (discriminator only, no lamports)
        let ix = CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1],
            data: (TRANSFER as u32).to_le_bytes().to_vec(),
        };
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }

    #[test]
    fn test_empty_data_returns_none() {
        let decoder = SystemProgramDecoder;
        let ix = CompiledInstruction {
            program_id_index: 0,
            accounts: vec![0, 1],
            data: vec![],
        };
        assert!(decoder.decode_event(&ix, &make_accounts()).is_none());
    }
}
