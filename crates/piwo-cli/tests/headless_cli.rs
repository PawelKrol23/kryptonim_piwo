//! Process-level headless CLI integration tests (`PIWO21`).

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
