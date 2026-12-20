// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Optional interoperability between QuantInfer and Candle tensors.

#![forbid(unsafe_code)]

#[cfg(feature = "candle")]
mod interop;

#[cfg(feature = "candle")]
pub use interop::*;
