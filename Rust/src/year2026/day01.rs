use std::collections::HashMap;
use std::fmt::Display;

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.parse::<i64>().ok())
        .collect()
}

pub fn part1(input: &str) -> impl Display {
    let numbers = parse(input);

    let mut counter: HashMap<i64, usize> = HashMap::new();

    for number in numbers {
        *counter.entry(number).or_default() += 1;
    }

    let mut frequencies: Vec<(i64, usize)> = counter.into_iter().collect();

    frequencies.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    frequencies
        .iter()
        .take(3)
        .map(|&(number, _)| number)
        .product::<i64>()
}

pub fn part2(input: &str) -> impl Display {
    let numbers = parse(input);

    let mut counter: HashMap<i64, usize> = HashMap::new();

    for number in numbers {
        *counter.entry(number).or_default() += 1;
    }

    let mut frequencies: Vec<(i64, usize)> = counter.into_iter().collect();

    frequencies.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    frequencies
        .iter()
        .rev()
        .take(3)
        .map(|&(number, _)| number)
        .product::<i64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = "1\n2\n2\n3\n3\n3\n4";
        assert_eq!(part1(input).to_string(), "24");
    }
}
