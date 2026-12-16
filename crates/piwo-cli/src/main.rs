//! Headless CLI binary for running geometry analysis without a window (`PIWO21`).

#![forbid(unsafe_code)]

use std::io::Read as _;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use piwo_app::{
    BuiltinThinning, HeadlessAnalysisOptions, MaskPolarity, format_analysis_result_json,
    format_analysis_result_text, run_headless_ascii_analysis, run_headless_file_analysis,
};

/// Command-line interface for running `LevelMap` and `BinaryMask` analysis without a GUI window.
#[derive(Debug, Parser)]
#[command(
    version,
    about = "Analiza geometrii Level Map i Binary Mask bez okna GUI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Runs headless geometry analysis on an ASCII binary mask (`#` = 1, `.` = 0).
    #[command(about = "Uruchamia analizę na masce binarnej ASCII ('#' = 1, '.' = 0)")]
    Analyze {
        /// Path to an ASCII mask file, or `-` to read from standard input.
        #[arg(
            short,
            long,
            help = "Ścieżka do pliku maski ASCII albo '-' dla wejścia standardowego (stdin)"
        )]
        input: PathBuf,

        /// Polarity assigned to foreground `1` values in the mask.
        #[arg(
            short,
            long,
            value_enum,
            default_value_t = CliPolarity::Terrain,
            help = "Polaryzacja maski (terrain lub free-space)"
        )]
        polarity: CliPolarity,

        /// Thinning method identifier selected via the explicit contract.
        #[arg(
            short,
            long,
            default_value = "guo-hall",
            help = "Nazwa metody ścieniania (guo-hall lub pass-through)"
        )]
        thinning: String,

        /// Optional source identifier recorded in `AnalysisResult`.
        #[arg(long, help = "Identyfikator źródła zapisywany w AnalysisResult")]
        source_id: Option<String>,

        /// Include ordinary `PathPoint` (`CN = 2`) pixels in `feature_points`.
        #[arg(
            long,
            default_value_t = false,
            help = "Uwzględnij zwykłe punkty ścieżki (CN = 2) na liście Feature Point"
        )]
        include_path_points: bool,

        /// Output format (`text` or `json`).
        #[arg(
            short,
            long,
            value_enum,
            default_value_t = OutputFormat::Text,
            help = "Format wyjścia (text lub json)"
        )]
        format: OutputFormat,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliPolarity {
    Terrain,
    FreeSpace,
}

impl From<CliPolarity> for MaskPolarity {
    fn from(value: CliPolarity) -> Self {
        match value {
            CliPolarity::Terrain => Self::Terrain,
            CliPolarity::FreeSpace => Self::FreeSpace,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze {
            input,
            polarity,
            thinning,
            source_id,
            include_path_points,
            format,
        } => {
            let thinning_method = BuiltinThinning::from_name(&thinning)?;
            let resolved_source = source_id.unwrap_or_else(|| input.display().to_string());

            let options = HeadlessAnalysisOptions {
                source_id: resolved_source,
                source_version: 0,
                polarity: polarity.into(),
                thinning: thinning_method,
                include_path_points,
            };

            let result = if input.as_os_str() == "-" {
                let mut buffer = String::new();
                std::io::stdin()
                    .read_to_string(&mut buffer)
                    .map_err(|err| anyhow::anyhow!("nie udało się odczytać stdin: {err}"))?;
                run_headless_ascii_analysis(&buffer, &options)?
            } else {
                run_headless_file_analysis(&input, &options)?
            };

            match format {
                OutputFormat::Text => {
                    println!("{}", format_analysis_result_text(&result));
                }
                OutputFormat::Json => {
                    println!("{}", format_analysis_result_json(&result)?);
                }
            }
        }
    }

    Ok(())
}
