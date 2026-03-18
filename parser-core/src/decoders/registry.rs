//! Program decoder registry: maps program ID (base58) to a decoder so new programs
//! (Jupiter, Raydium, etc.) can be added without changing the core parser.

use std::collections::HashMap;

use solana_sdk::instruction::CompiledInstruction;

use crate::models::{ParsedEvent, ParsedInstruction};

/// Trait for program-specific instruction decoders.
///
/// Implement this trait for each program whose instructions you want to decode
/// into structured data. Register implementations via `DecoderRegistry::register`.
pub trait Decoder: Send + Sync {
    /// The program's canonical base58 public key this decoder handles.
    fn program_id(&self) -> &str;

    /// Decode a compiled instruction into a structured `ParsedInstruction`.
    /// Return `None` if the instruction cannot be decoded (e.g. unknown discriminator).
    fn decode_instruction(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction>;

    /// Extract a semantic event from this instruction, if applicable.
    /// Most decoders return `None`; only override for programs that emit indexer events.
    fn decode_event(
        &self,
        _instruction: &CompiledInstruction,
        _accounts: &[String],
    ) -> Option<ParsedEvent> {
        None
    }
}

pub struct DecoderRegistry {
    decoders: HashMap<String, Box<dyn Decoder>>,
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

    /// Register a decoder for a specific program.
    /// Overwrites any existing decoder for the same program ID.
    pub fn register(&mut self, decoder: Box<dyn Decoder>) {
        self.decoders
            .insert(decoder.program_id().to_string(), decoder);
    }

    pub fn register_defaults(&mut self) {
        self.register(Box::new(super::SystemProgramDecoder));
        self.register(Box::new(super::TokenProgramDecoder));
        self.register(Box::new(super::AtaProgramDecoder));
        self.register(Box::new(super::ComputeProgramDecoder));
    }

    /// Decode instruction for the given program ID, returning None if no decoder is registered.
    pub fn decode_instruction(
        &self,
        program_id: &str,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction> {
        self.decoders
            .get(program_id)
            .and_then(|d| d.decode_instruction(instruction, accounts))
    }

    /// Attempt to extract an event from the given instruction, returning None if no decoder
    /// is registered or the decoder does not emit events for this instruction.
    pub fn decode_event(
        &self,
        program_id: &str,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedEvent> {
        self.decoders
            .get(program_id)
            .and_then(|d| d.decode_event(instruction, accounts))
    }
}
