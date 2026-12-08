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

fn query(seed: &str, start: usize, len: usize) -> String {
    let mut pw_len = seed.len();
    let mut i = 0;
    while pw_len < start {
        i += 1;
        pw_len += i;
    }

    if i < 100 {
        let mut password = seed.to_string();

        for i in 1.. {
            if password.len() >= start + len {
                break;
            }

            let extend: String = password[(i - 1)..(i * 2 - 1)].chars().rev().collect();
            password.extend(extend.chars());
        }

        return password[(start)..(start + len)].to_string();
    }

    if pw_len < start + len {
        todo!()
    }

    let offset = pw_len - start - len;

    query(seed, i + offset, len).chars().rev().collect()
}

pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(": ")?.1;
    let start: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();
    let len: usize = lines.next()?.split_once(": ")?.1.parse().unwrap();

    let start = start + 100_000_000_000_000;

    Some(query(seed, start, len))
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
