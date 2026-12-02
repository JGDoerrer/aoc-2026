advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = vec![0; 1000];

    let mut max = [(0, 0); 3];

    for line in input.lines() {
        let num: usize = line.parse().unwrap();
        counts[num] += 1;
    }

    for (num, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        for i in 0..3 {
            if max[i].0 < count {
                max.copy_within(i..2, i + 1);
                max[i] = (count, num);

                break;
            }
        }
    }

    Some(max.into_iter().map(|(_, i)| i as u64).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = vec![0; 1000];

    for line in input.lines() {
        let num: usize = line.parse().unwrap();
        counts[num] += 1;
    }

    let mut min = [(i32::MAX, 0); 3];

    for (num, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        for i in 0..3 {
            if min[i].0 > count {
                min.copy_within(i..2, i + 1);
                min[i] = (count, num);
                break;
            }
        }
    }

    Some(min.into_iter().map(|(_, i)| i as u64).product())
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
