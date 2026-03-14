//! Program decoder registry: maps program ID (base58) to a decoder so new programs
//! (Jupiter, Raydium, etc.) can be added without changing the parser.

use std::collections::HashMap;

use solana_sdk::instruction::CompiledInstruction;

use crate::models::ParsedInstruction;

pub trait ProgramDecoder: Send + Sync {
    fn decode(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction>;
}

pub struct DecoderRegistry {
    decoders: HashMap<String, Box<dyn ProgramDecoder>>,
}

impl Default for DecoderRegistry {
    fn default() -> Self {
        let mut r = DecoderRegistry {
            decoders: HashMap::new(),
        };
        r.register_defaults();
        r
    }
}

impl DecoderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, program_id: &str, decoder: Box<dyn ProgramDecoder>) {
        self.decoders.insert(program_id.to_string(), decoder);
    }

    pub fn register_defaults(&mut self) {
        self.register(
            "11111111111111111111111111111111",
            Box::new(super::SystemProgramDecoder),
        );
        self.register(
            "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
            Box::new(super::TokenProgramDecoder),
        );
        self.register(
            "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
            Box::new(super::AtaProgramDecoder),
        );
        self.register(
            "ComputeBudget111111111111111111111111111111",
            Box::new(super::ComputeProgramDecoder),
        );
    }

    pub fn decode(
        &self,
        program_id: &str,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction> {
        self.decoders
            .get(program_id)
            .and_then(|d| d.decode(instruction, accounts))
    }
}
