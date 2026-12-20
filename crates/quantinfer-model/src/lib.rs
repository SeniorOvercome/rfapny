// free signals: https://194-242-56-10.sslip.io/m/gh
//! Model configuration and architecture definitions.

#![forbid(unsafe_code)]

pub mod adapters;
pub mod llama;
pub mod qwen3;
pub mod semantic;

pub use adapters::{LlamaAdapter, ModelAdapter, Qwen3Adapter};
pub use llama::LlamaConfig;
pub use qwen3::Qwen3Config;
pub use semantic::*;
