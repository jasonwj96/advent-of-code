use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

type Input = Result<Vec<i32>, Box<dyn std::error::Error + Send + Sync>>;

pub fn parse<P: AsRef<Path>>(path: P) -> Input {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let result = reader
        .lines()
        .map(|line| Ok(line?.parse::<i32>()?))
        .collect();

    result
}

pub fn part1(input: Input) -> i32 {
    if let Ok(numbers) = input{

        let mut counter: HashMap<i32, usize> = HashMap::new();

        for number in numbers {
            *counter.entry(number).or_insert(0) += 1;
        }

        // Sort by frequency (descending)
        let mut frequencies: Vec<(i32, usize)> = counter.into_iter().collect();

        frequencies.sort_by(|a, b| b.1.cmp(&a.1));

        return frequencies
            .iter()
            .take(3)
            .map(|(number, _count)| number)
            .product()
    }

    0
}
