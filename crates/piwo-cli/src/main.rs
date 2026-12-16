//! Binarka bez okna (PIWO21).

#![forbid(unsafe_code)]

use clap::Parser;

/// Analiza Level Map bez interfejsu graficznego.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {}

fn main() -> anyhow::Result<()> {
    let _cli = Cli::parse();
    Ok(())
}
