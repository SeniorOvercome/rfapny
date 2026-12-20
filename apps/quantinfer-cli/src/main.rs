// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! QuantInfer command-line entry point.

mod backend;
mod calibration;
mod commands;

fn main() {
    if let Err(error) = commands::run() {
        eprintln!("quantinfer: {error}");
        std::process::exit(1);
    }
}
