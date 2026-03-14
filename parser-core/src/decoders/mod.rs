mod ata_program;
mod registry;
mod system_program;
mod token_program;
mod compute_program;

pub use registry::{DecoderRegistry, ProgramDecoder};
pub use system_program::SystemProgramDecoder;
pub use token_program::TokenProgramDecoder;
pub use ata_program::AtaProgramDecoder;
pub use compute_program::ComputeProgramDecoder;