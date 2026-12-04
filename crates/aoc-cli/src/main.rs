mod client;
mod puzzle;
mod scaffold;
mod token;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use client::Client;

pub const YEAR: i16 = 2026;

#[derive(Parser)]
#[command(name = "aoc", about = "Advent of Code 2026 helper")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Store your adventofcode.com session cookie in the macOS keychain.
    Login,
    /// Remove the stored session cookie.
    Logout,
    /// Download a day's input and first example into data/dayNN/.
    Fetch {
        /// Defaults to today's puzzle during December.
        day: Option<u8>,
        /// Re-download input.txt even if it already exists.
        #[arg(long)]
        force: bool,
    },
    /// Create days/dayNN from the template, then fetch its data.
    New {
        /// Defaults to today's puzzle during December.
        day: Option<u8>,
        /// Only scaffold the project; don't hit the network.
        #[arg(long)]
        no_fetch: bool,
    },
    /// Open the puzzle page in the browser.
    Open {
        /// Defaults to today's puzzle during December.
        day: Option<u8>,
    },
}

/// The workspace root, fixed at compile time so the CLI works from any
/// directory (including when installed with `cargo install --path`).
fn repo_root() -> Result<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .context("locating the workspace root")
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = repo_root()?;
    match cli.cmd {
        Cmd::Login => token::store(),
        Cmd::Logout => token::delete(),
        Cmd::Fetch { day, force } => fetch(&root, puzzle::resolve_day(day)?, force),
        Cmd::New { day, no_fetch } => {
            let day = puzzle::resolve_day(day)?;
            let dir = scaffold::create_day(&root, day)?;
            eprintln!("created {}", rel(&root, &dir));
            if !no_fetch {
                fetch(&root, day, false)?;
            }
            eprintln!("\nnext: cd {} && bacon", rel(&root, &dir));
            Ok(())
        }
        Cmd::Open { day } => {
            let day = puzzle::resolve_day(day)?;
            let url = format!("https://adventofcode.com/{YEAR}/day/{day}");
            std::process::Command::new("open").arg(&url).status()?;
            Ok(())
        }
    }
}

fn fetch(root: &Path, day: u8, force: bool) -> Result<()> {
    puzzle::ensure_unlocked(day)?;
    let client = Client::new(token::get()?);
    let dir = root.join("data").join(format!("day{day:02}"));
    fs::create_dir_all(&dir)?;

    let input_path = dir.join("input.txt");
    if input_path.exists() && !force {
        eprintln!("{} already exists (use --force to re-download)", rel(root, &input_path));
    } else {
        fs::write(&input_path, client.input(day)?)?;
        eprintln!("wrote {}", rel(root, &input_path));
    }

    // Never overwritten, even with --force: samples are often hand-edited
    // after the heuristic picks the wrong block.
    let sample_path = dir.join("sample1.txt");
    if sample_path.exists() {
        return Ok(());
    }
    match puzzle::first_example(&client.puzzle_page(day)?) {
        Some(example) => {
            fs::write(&sample_path, &example)?;
            eprintln!("wrote {} — check it's the right block:\n", rel(root, &sample_path));
            eprintln!("{}", example.trim_end());
        }
        None => eprintln!("no example block found; create {} by hand", rel(root, &sample_path)),
    }
    Ok(())
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).display().to_string()
}
