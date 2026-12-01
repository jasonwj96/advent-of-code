use std::{fs, time::Instant};

use anyhow::{anyhow, Context, Result};
use clap::Parser;

use aoc_rust::solutions;

#[derive(Parser)]
#[command(version, about = "Advent of Code runner")]
struct Cli {
    #[arg(short, long, default_value_t = 2026)]
    year: u16,

    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
    part: u8,
}

type Solver = fn(&str) -> String;

struct Entry {
    year: u16,
    day: u8,
    parts: [Solver; 2],
}

/// Builds one `Entry` per (year, day) from the list in lib.rs.
macro_rules! entries {
    ($($year:ident => $($day:ident)*),* $(,)?) => {
        vec![$($(
            Entry {
                year: stringify!($year)[4..].parse().unwrap(), // "year2026" -> 2026
                day: stringify!($day)[3..].parse().unwrap(),   // "day01"   -> 1
                parts: [
                    |i| aoc_rust::$year::$day::part1(i).to_string(),
                    |i| aoc_rust::$year::$day::part2(i).to_string(),
                ],
            },
        )*)*]
    };
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let entry = solutions!(entries)
        .into_iter()
        .find(|e| e.year == cli.year && e.day == cli.day)
        .ok_or_else(|| {
            anyhow!(
                "{} day {:02} is not registered in lib.rs",
                cli.year,
                cli.day
            )
        })?;

    let path = format!(
        "{}/src/year{}/inputs/day{:02}.txt",
        env!("CARGO_MANIFEST_DIR"),
        cli.year,
        cli.day
    );

    let data = fs::read_to_string(&path).with_context(|| format!("missing input file: {path}"))?;

    let start = Instant::now();
    let answer = entry.parts[usize::from(cli.part) - 1](data.trim_end());
    let elapsed = start.elapsed();

    println!(
        "{} day {:02} part {}: {answer}  ({elapsed:.2?})",
        cli.year, cli.day, cli.part
    );
    Ok(())
}
