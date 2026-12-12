//! Shared helpers for Advent of Code solutions.
pub mod astar;
pub mod cartesian;
pub mod gaussian;

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, anyhow};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

/// Installs a global `tracing` subscriber that writes to stderr, filtered by
/// the `RUST_LOG` environment variable. Defaults to error log level.
///
/// `RUST_LOG` configures env-filter. Examples: `RUST_LOG=debug` or
/// `RUST_LOG=day01=trace`.
fn init_logging() -> Result<()> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::ERROR.into())
        .from_env()?;
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
    Ok(())
}

/// Reads the puzzle input for `year`/`day` from `./inputs/<year>/dayNN.txt`
fn read_input(year: u16, day: u8) -> Result<String> {
    read(&inputs_dir(year).join(format!("day{day:02}.txt")))
}

/// Runs both parts of a solution on every example file and then on the real
/// input for `year` and `day`, printing each answer with its elapsed time.
///
/// ## Examples
///
/// Example files are optional and located at `inputs/YYYY/dayDD.example*.txt`
/// (e.g. `./inputs/2026/day01.example.txt`, `./inputs/2025/day01.example2.txt`).
/// Examples are run in sorted order.
///
/// ## Errors
///
/// Returns an error if logging cannot be initialised, or if either part fails on
/// any example or on the real input.
pub fn run<A: Display, B: Display, E: Display>(
    year: u16,
    day: u8,
    part1: impl Fn(&str) -> Result<A, E>,
    part2: impl Fn(&str) -> Result<B, E>,
) -> Result<()>
where
    anyhow::Error: From<E>,
{
    init_logging()?;
    for path in example_paths(year, day) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        println!("== {name} ==");
        let input = read(&path)?;
        if let Err(err) = run_parts(&input, &part1, &part2) {
            println!("{err}");
        }
    }
    println!("== input ==");
    let input = read_input(year, day)?;
    run_parts(&input, &part1, &part2)?;
    Ok(())
}

fn run_parts<A: Display, B: Display, E>(
    input: &str,
    part1: impl Fn(&str) -> Result<A, E>,
    part2: impl Fn(&str) -> Result<B, E>,
) -> Result<(), E> {
    timed("part 1", || part1(input))?;
    timed("part 2", || part2(input))
}

fn timed<T: Display, E>(label: &str, f: impl FnOnce() -> Result<T, E>) -> Result<(), E> {
    let start = Instant::now();
    let answer = f()?;
    println!("{label}: {answer} ({:?})", start.elapsed());
    Ok(())
}

fn inputs_dir(year: u16) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("inputs")
        .join(year.to_string())
}

/// Find and return a sorted list of files that have a filename like
/// `./inputs/YYYY/dayDD.example*.txt` with * matching 0 or more filenames.
fn example_paths(year: u16, day: u8) -> Vec<PathBuf> {
    let prefix = format!("day{day:02}.example");
    let Ok(entries) = std::fs::read_dir(inputs_dir(year)) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let is_txt = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"));
            is_txt
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
        })
        .collect();
    paths.sort();
    paths
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .map_err(|e| anyhow!("failed to read input {}: {e}", path.display()))
}
