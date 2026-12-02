use std::fmt::Display;

const COLORS: &str = "roygbv";

pub fn part1(input: &str) -> impl Display {
    let n = COLORS.len();
    let mut current = 0;

    input
        .chars()
        .filter_map(|c| COLORS.find(c))
        .map(|next| {
            let distance = (next + n - current - 1) % n + 1;

            current = next;

            distance
        })
        .sum::<usize>()
}

pub fn part2(_input: &str) -> impl Display {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb").to_string(), "16");
        assert_eq!(part1("roygbv").to_string(), "11");
        assert_eq!(part1("vbgyor").to_string(), "30");
        assert_eq!(part1("vvvvvv").to_string(), "35");
    }
}
