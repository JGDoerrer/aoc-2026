use advent_of_code::counting_set::Countable;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let program = input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    });

    let mut dist = 0;
    let mut current = 0;
    for next in program {
        if next > current {
            dist += next - current;
        } else {
            dist += 6 + next - current;
        }
        current = next;
    }

    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .counts();

    let mut dist = 0;
    let mut last = 0;

    for i in [0, 5, 4, 3, 2, 1] {
        let count = counts.get_count(&i);

        dist += count * 6;
        if last != i {
            dist -= if last == 0 { 6 } else { last } - i;
        }
        last = i;
    }

    Some(dist as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
