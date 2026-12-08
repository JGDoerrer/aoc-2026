advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(": ")?.1;
    let start: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();
    let len: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();

    let mut password = seed.to_string();
    let start = start - 1;

    for i in 1.. {
        if password.len() >= start + len {
            break;
        }

        let extend: String = password[(i - 1)..(i * 2 - 1)].chars().rev().collect();
        password.extend(extend.chars());
    }

    Some(password[start..(start + len)].to_string())
}

fn get_char(seed: &str, mut index: usize) -> char {
    while index >= seed.len() {
        let mut pw_len = seed.len();
        let mut i = 0;
        while pw_len <= index {
            i += 1;
            pw_len += i;
        }

        let offset = pw_len - index - 1;

        index = i - 1 + offset;
    }

    return seed.chars().nth(index).unwrap();
}

pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(": ")?.1;
    let start: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();
    let len: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();

    let start = start + 100000000000000 - 1;

    Some((start..start + len).map(|i| get_char(seed, i)).collect())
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
