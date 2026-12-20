// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Optional WASI-NN host integration for native QuantInfer models.

#![forbid(unsafe_code)]

#[cfg(feature = "wasmtime-host")]
mod host;

#[cfg(feature = "wasmtime-host")]
pub use host::{QuantInferBackend, WasiNnLimits};
