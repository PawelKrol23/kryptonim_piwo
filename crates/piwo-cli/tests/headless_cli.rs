//! Process-level headless CLI integration tests (`PIWO05`, `PIWO21`).

use std::io::Write as _;
use std::process::{Command, Stdio};

fn headless_command() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_piwo-cli"));
    // Explicitly strip windowing environment variables to verify zero GUI dependency.
    cmd.env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
    cmd
}

#[test]
fn runs_analysis_via_stdin_without_display_and_outputs_text() {
    let mut child = headless_command()
        .args(["analyze", "--input", "-", "--source-id", "branch-fixture"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"#.#\n.#.\n.#.\n")
        .unwrap();

    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Źródło: branch-fixture"));
    assert!(stdout.contains("CN=3, Rozgałęzienie (Bifurcation)"));
    assert!(stdout.contains("CN=1, Zakończenie (Endpoint) [brzeg]"));
}

#[test]
fn runs_analysis_and_outputs_json() {
    let mut child = headless_command()
        .args([
            "analyze",
            "--input",
            "-",
            "--polarity",
            "free-space",
            "--format",
            "json",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"...\n.#.\n...\n")
        .unwrap();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"polarity\": \"FreeSpace\""));
    assert!(stdout.contains("\"thinning_method\": \"guo-hall\""));
    assert!(stdout.contains("\"category\": \"Isolated\""));
}

#[test]
fn thins_thick_terrain_mask_with_guo_hall_in_cli() {
    let mut child = headless_command()
        .args(["analyze", "--input", "-", "--thinning", "guo-hall"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            b".........\n\
              .#######.\n\
              .#######.\n\
              .#######.\n\
              .........\n",
        )
        .unwrap();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("thinning=guo-hall"));
    assert!(stdout.contains("Punkty charakterystyczne (2):"));
    assert!(stdout.contains("CN=1, Zakończenie (Endpoint)"));
}

#[test]
fn reports_clean_error_for_unknown_thinning_method() {
    let mut child = headless_command()
        .args(["analyze", "--input", "-", "--thinning", "non-existent"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Nieznana metoda analizy"));
}

fn run_with_stdin(args: &[&str], stdin: &[u8]) -> std::process::Output {
    let mut child = headless_command()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The CLI may reject its arguments and exit before reading stdin; the test then checks
    // the exit status and stderr, so a broken pipe here is not a failure.
    match child.stdin.take().unwrap().write_all(stdin) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(err) => panic!("writing CLI stdin failed: {err}"),
    }
    child.wait_with_output().unwrap()
}

const THIN_CONNECTION: &[u8] = b"...........\n\
    .###...###.\n\
    .#########.\n\
    .###...###.\n\
    ...........\n";

#[test]
fn applies_preprocessing_filter_before_thinning() {
    let output = run_with_stdin(
        &[
            "analyze",
            "--input",
            "-",
            "--filter",
            "opening:1",
            "--format",
            "json",
        ],
        THIN_CONNECTION,
    );
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"preprocessing_method\": \"mask-filters\""));
    assert!(stdout.contains("\"kind\": \"opening\""));
    assert!(stdout.contains("\"radius\": 1"));
}

#[test]
fn reports_disabled_preprocessing_in_text_output() {
    let output = run_with_stdin(&["analyze", "--input", "-"], THIN_CONNECTION);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Preprocessing: wyłączony"));
}

#[test]
fn compares_mask_before_and_after_preprocessing() {
    let output = run_with_stdin(
        &["preprocess", "--input", "-", "--filter", "opening"],
        THIN_CONNECTION,
    );
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Preprocessing: otwarcie r=1 (okno 3×3)"));
    assert!(stdout.contains("Składowe 8-spójne przed / po: 1 / 2"));
    assert!(stdout.contains(".###---###."));
}

#[test]
fn reports_clean_error_for_invalid_filter() {
    let output = run_with_stdin(
        &["preprocess", "--input", "-", "--filter", "median:9"],
        THIN_CONNECTION,
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Promień filtra Preprocessing musi mieścić się w zakresie 1–3"));
}

/// Regression: the CLI rejects the filter and exits without reading stdin, so writing the
/// mask may fail with a broken pipe. Input larger than a pipe buffer makes the race certain.
#[test]
fn reports_invalid_filter_without_reading_large_input() {
    let row = ".".repeat(1023) + "\n";
    let large_mask = row.repeat(1024);
    let output = run_with_stdin(
        &["preprocess", "--input", "-", "--filter", "median:9"],
        large_mask.as_bytes(),
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Promień filtra Preprocessing musi mieścić się w zakresie 1–3"));
}
