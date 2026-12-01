use std::env;
use aoc_rust::year2026::day01;


fn main() -> std::io::Result<()> {
    let cwd = env::current_dir()?;

    let current_year = "2026";
    let current_day = "01";

    let path = cwd
        .join("src")
        .join(format!("year{}", current_year))
        .join("inputs")
        .join(format!("day{}.txt", current_day));

    let input = day01::parse(path)
        .map_err(|e| std::io::Error::other(e))?;

    let result = day01::part1(Ok(input));

    println!("part 1: {}", result);

    Ok(())
}