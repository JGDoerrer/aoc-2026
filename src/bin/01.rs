use std::cmp::Reverse;

use advent_of_code::counting_set::Countable;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts: Vec<(u64, usize)> = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .collect();

    counts.sort_by_key(|(_, count)| Reverse(*count));

    Some(counts.into_iter().map(|(i, _)| i).take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts: Vec<(u64, usize)> = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .collect();

    counts.sort_by_key(|(_, count)| *count);

    Some(counts.into_iter().map(|(i, _)| i).take(3).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
