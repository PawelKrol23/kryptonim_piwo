//! Headless CLI binary for running geometry analysis without a window (`PIWO21`)
//! comparing masks before and after `Preprocessing` (`PIWO05`) and comparing the two
//! `Thinning` methods (`PIWO15`).

#![forbid(unsafe_code)]

use std::io::Read as _;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use piwo_app::{
    BuiltinThinning, COMPARED_THINNING_METHODS, HeadlessAnalysisOptions, MaskFilter, MaskPolarity,
    compare_ascii_mask_preprocessing, compare_file_mask_preprocessing, compare_thinning_methods,
    format_analysis_result_json, format_analysis_result_text, format_preprocessing_comparison_text,
    format_thinning_comparison_text, mask_from_ascii, parse_mask_filter,
    run_headless_ascii_analysis, run_headless_file_analysis, thinning_benchmark_mask,
    thinning_comparison_examples, thinning_method_label, thinning_method_source,
};

const FILTER_HELP: &str = "Krok Preprocessing w postaci rodzaj[:promień], np. median:1; \
    rodzaje: median, opening, closing; promień 1–3; flagę można powtórzyć";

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
            help = "Nazwa metody ścieniania (guo-hall, sequential lub pass-through)"
        )]
        thinning: String,

        /// Optional source identifier recorded in `AnalysisResult`.
        #[arg(long, help = "Identyfikator źródła zapisywany w AnalysisResult")]
        source_id: Option<String>,

        /// `Preprocessing` steps applied before thinning, in the given order.
        #[arg(long = "filter", value_name = "RODZAJ[:PROMIEŃ]", help = FILTER_HELP)]
        filters: Vec<String>,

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

    /// Compares an ASCII binary mask before and after `Preprocessing` steps.
    #[command(about = "Porównuje maskę binarną ASCII przed i po Preprocessing")]
    Preprocess {
        /// Path to an ASCII mask file, or `-` to read from standard input.
        #[arg(
            short,
            long,
            help = "Ścieżka do pliku maski ASCII albo '-' dla wejścia standardowego (stdin)"
        )]
        input: PathBuf,

        /// `Preprocessing` steps applied in the given order.
        #[arg(long = "filter", value_name = "RODZAJ[:PROMIEŃ]", help = FILTER_HELP)]
        filters: Vec<String>,
    },

    /// Compares the two `Thinning` methods on identical input (`PIWO15`).
    #[command(
        name = "compare-thinning",
        about = "Porównuje dwie metody Thinning na tym samym wejściu (wynik, czas, spójność)"
    )]
    CompareThinning {
        /// ASCII mask file or `-` for stdin; without it the shared examples are compared.
        #[arg(
            short,
            long,
            help = "Plik maski ASCII albo '-' dla stdin; bez tej opcji porównywane są wspólne przykłady"
        )]
        input: Option<PathBuf>,

        /// Number of timed repetitions per method; the median is reported.
        #[arg(
            short,
            long,
            default_value_t = 21,
            help = "Liczba powtórzeń pomiaru czasu dla każdej metody (raportowana jest mediana)"
        )]
        repeats: u32,

        /// Adds a synthetic square mask of this size (frame with a cross) for timing.
        #[arg(
            long,
            value_name = "ROZMIAR",
            help = "Dodaje syntetyczną maskę ROZMIAR × ROZMIAR (ramka z krzyżem) do pomiaru czasu"
        )]
        benchmark: Vec<u32>,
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
            filters,
            source_id,
            include_path_points,
            format,
        } => {
            let thinning_method = BuiltinThinning::from_name(&thinning)?;
            let preprocessing = parse_filters(&filters)?;
            let resolved_source = source_id.unwrap_or_else(|| input.display().to_string());

            let options = HeadlessAnalysisOptions {
                source_id: resolved_source,
                source_version: 0,
                polarity: polarity.into(),
                thinning: thinning_method,
                include_path_points,
                preprocessing,
            };

            let result = if is_stdin(&input) {
                run_headless_ascii_analysis(&read_stdin()?, &options)?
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
        Commands::Preprocess { input, filters } => {
            let steps = parse_filters(&filters)?;
            let comparison = if is_stdin(&input) {
                compare_ascii_mask_preprocessing(&read_stdin()?, &steps)?
            } else {
                compare_file_mask_preprocessing(&input, &steps)?
            };
            println!(
                "{}",
                format_preprocessing_comparison_text(&comparison, &steps)
            );
        }
        Commands::CompareThinning {
            input,
            repeats,
            benchmark,
        } => compare_thinning(input, repeats, &benchmark)?,
    }

    Ok(())
}

fn compare_thinning(input: Option<PathBuf>, repeats: u32, benchmark: &[u32]) -> anyhow::Result<()> {
    println!("Porównywane metody Thinning:");
    for method in COMPARED_THINNING_METHODS {
        println!(
            "- {} [{}]: {}",
            thinning_method_label(method),
            method.method().name(),
            thinning_method_source(method)
        );
    }
    println!();

    let mut masks = Vec::new();
    match input {
        Some(path) => {
            let text = if is_stdin(&path) {
                read_stdin()?
            } else {
                std::fs::read_to_string(&path).map_err(|err| {
                    anyhow::anyhow!("nie udało się odczytać pliku {}: {err}", path.display())
                })?
            };
            masks.push((path.display().to_string(), mask_from_ascii(&text)?));
        }
        None if benchmark.is_empty() => {
            for (name, mask) in thinning_comparison_examples() {
                masks.push((name.to_owned(), mask));
            }
        }
        None => {}
    }
    for &size in benchmark {
        masks.push((
            format!("syntetyczna {size} × {size}"),
            thinning_benchmark_mask(size)?,
        ));
    }

    let cancel = std::sync::atomic::AtomicBool::new(false);
    for (name, mask) in masks {
        let comparison = compare_thinning_methods(&mask, repeats, &cancel)?;
        println!("{}", format_thinning_comparison_text(&name, &comparison));
    }
    Ok(())
}

fn parse_filters(specs: &[String]) -> anyhow::Result<Vec<MaskFilter>> {
    Ok(specs
        .iter()
        .map(|spec| parse_mask_filter(spec))
        .collect::<Result<_, _>>()?)
}

fn is_stdin(input: &std::path::Path) -> bool {
    input.as_os_str() == "-"
}

fn read_stdin() -> anyhow::Result<String> {
    let mut buffer = String::new();
    std::io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|err| anyhow::anyhow!("nie udało się odczytać stdin: {err}"))?;
    Ok(buffer)
}
