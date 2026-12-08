advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(": ")?.1;
    let start: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();
    let len: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();

    let mut password = seed.to_string();

    for i in 1.. {
        if password.len() >= start + len {
            break;
        }

        let extend: String = password[(i - 1)..(i * 2 - 1)].chars().rev().collect();
        password.extend(extend.chars());
    }

    Some(password[(start - 1)..(start + len - 1)].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(": ")?.1;
    let start: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();
    let len: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();

    let start = start + 100_000_000_000_000;

    let mut password = seed.to_string();

    // for i in 1.. {
    //     if password.len() >= start + len {
    //         break;
    //     }

    //     let extend: String = password[(i - 1)..(i * 2 - 1)].chars().rev().collect();
    //     password.extend(extend.chars());
    //     dbg!(&password);
    // }

    // Some(password[(start - 1)..(start + len - 1)].to_string())
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
