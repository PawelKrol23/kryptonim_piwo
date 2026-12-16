//! Headless CLI binary for running analysis without a window (PIWO21).

#![forbid(unsafe_code)]

use clap::Parser;

/// Command-line interface for running Level Map analysis without a GUI window.
#[derive(Debug, Parser)]
#[command(version, about = "Analiza Level Map bez interfejsu graficznego")]
struct Cli {}

fn main() -> anyhow::Result<()> {
    let _cli = Cli::parse();
    Ok(())
}
