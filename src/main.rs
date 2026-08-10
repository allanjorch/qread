//! qread — locate and decode QR codes in an image.

use clap::Parser;
use owo_colors::OwoColorize;
use qread::{decode_path, QrHit, QreadError};
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

/// Exit: 0 = one or more codes decoded, 1 = none found, 2 = error.
#[derive(Debug, Parser)]
#[command(
    name = "qread",
    version,
    about = "Locate and decode QR codes in an image",
    long_about = "Read an image file, find one or more QR codes, and print the decoded payloads.\n\n\
When exactly one QR code is found, its payload is also copied to the system clipboard\n\
(Linux X11/Wayland, macOS, Windows).\n\n\
Exit codes:\n  0  at least one QR code decoded\n  1  no QR codes found\n  2  error (missing file, unreadable image, etc.)"
)]
struct Cli {
    /// Image file to scan (PNG, JPEG, WebP, GIF, …)
    path: PathBuf,

    /// Emit JSON instead of plain text
    #[arg(short, long)]
    json: bool,

    /// Include bounding-box corners in output
    #[arg(short, long)]
    bounds: bool,

    /// Include QR version and ECC level in plain-text output
    #[arg(short, long)]
    meta: bool,

    /// Disable colored output (also respects the NO_COLOR env var)
    #[arg(long)]
    no_color: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match run(&cli) {
        Ok(n) if n > 0 => ExitCode::SUCCESS,
        Ok(_) => {
            if !cli.json {
                if use_color_stderr(&cli) {
                    eprintln!("{}", "no QR codes found".yellow());
                } else {
                    eprintln!("no QR codes found");
                }
            }
            ExitCode::from(1)
        }
        Err(e) => {
            if use_color_stderr(&cli) {
                eprintln!("{} {e}", "qread:".red().bold());
            } else {
                eprintln!("qread: {e}");
            }
            ExitCode::from(2)
        }
    }
}

fn run(cli: &Cli) -> Result<usize, QreadError> {
    let hits = decode_path(&cli.path)?;
    // Drop detections that failed to decode a payload.
    let hits: Vec<QrHit> = hits.into_iter().filter(|h| !h.data.is_empty()).collect();
    print_hits(&hits, cli);

    // Single hit: copy payload to the system clipboard (cross-platform).
    if hits.len() == 1 {
        copy_to_clipboard(&hits[0].data, cli);
    }

    Ok(hits.len())
}

/// Copy text to the clipboard. Failures are reported on stderr but never abort.
fn copy_to_clipboard(text: &str, cli: &Cli) {
    match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text.to_owned())) {
        Ok(()) => {
            if !cli.json {
                if use_color_stderr(cli) {
                    eprintln!("{}", "(copied to clipboard)".dimmed());
                } else {
                    eprintln!("(copied to clipboard)");
                }
            }
        }
        Err(e) => {
            if use_color_stderr(cli) {
                eprintln!(
                    "{} could not copy to clipboard: {e}",
                    "qread:".yellow().bold()
                );
            } else {
                eprintln!("qread: could not copy to clipboard: {e}");
            }
        }
    }
}

fn no_color_env() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
}

fn use_color_stdout(cli: &Cli) -> bool {
    !cli.no_color && !no_color_env() && io::stdout().is_terminal()
}

fn use_color_stderr(cli: &Cli) -> bool {
    !cli.no_color && !no_color_env() && io::stderr().is_terminal()
}

fn print_hits(hits: &[QrHit], cli: &Cli) {
    if cli.json {
        match serde_json::to_string_pretty(hits) {
            Ok(s) => println!("{s}"),
            Err(e) => eprintln!("qread: failed to serialize JSON: {e}"),
        }
        return;
    }

    let color = use_color_stdout(cli);
    let mut out = io::stdout().lock();

    for (i, hit) in hits.iter().enumerate() {
        // Consistent one-line format for single and multi: "QR N - <payload>"
        let n = i + 1;
        if color {
            let _ = writeln!(
                out,
                "{} {} {}",
                format!("QR {n}").magenta().bold(),
                "-".dimmed(),
                hit.data.green().bold()
            );
        } else {
            let _ = writeln!(out, "QR {n} - {}", hit.data);
        }

        if cli.meta {
            if let Some(v) = hit.version {
                write_kv(&mut out, color, "version", &v.to_string());
            }
            if let Some(ecc) = hit.ecc_level {
                let name = match ecc {
                    0 => "L",
                    1 => "M",
                    2 => "Q",
                    3 => "H",
                    _ => "?",
                };
                write_kv(&mut out, color, "ecc", &format!("{name} ({ecc})"));
            }
        }
        if cli.bounds {
            if let Some(b) = hit.bounds {
                let value = format!(
                    "({},{}) ({},{}) ({},{}) ({},{})",
                    b[0][0], b[0][1], b[1][0], b[1][1], b[2][0], b[2][1], b[3][0], b[3][1]
                );
                write_kv(&mut out, color, "bounds", &value);
            }
        }
    }
}

fn write_kv(out: &mut impl Write, color: bool, key: &str, value: &str) {
    if color {
        let _ = writeln!(out, "  {} {}", format!("{key}:").dimmed(), value);
    } else {
        let _ = writeln!(out, "  {key}: {value}");
    }
}
