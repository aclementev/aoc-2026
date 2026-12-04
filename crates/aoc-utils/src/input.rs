use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};

/// Root of the `data/` directory.
///
/// Resolved from this crate's location at compile time rather than from the
/// current directory, so solutions find their data whether they're run from
/// the workspace root, the day's folder, or by bacon/an IDE test runner.
pub fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("aoc-utils lives at <root>/crates/aoc-utils")
        .join("data")
}

pub fn data_path(day: u8, name: &str) -> PathBuf {
    data_dir().join(format!("day{day:02}")).join(name)
}

pub fn read_data(day: u8, name: &str) -> Result<String> {
    let path = data_path(day, name);
    std::fs::read_to_string(&path).with_context(|| {
        format!(
            "could not read {} (try `cargo aoc fetch {day}`)",
            path.display()
        )
    })
}

pub fn input(day: u8) -> Result<String> {
    read_data(day, "input.txt")
}

/// Reads `sampleN.txt`; puzzles sometimes have several examples.
pub fn sample(day: u8, n: u8) -> Result<String> {
    read_data(day, &format!("sample{n}.txt"))
}

/// Runs one part, printing its answer and how long it took.
pub fn run<T: Display>(label: &str, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let start = Instant::now();
    let answer = f().with_context(|| format!("{label} failed"))?;
    let elapsed = start.elapsed();
    println!("{label}: {answer}  ({elapsed:.2?})");
    Ok(answer)
}
