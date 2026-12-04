advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    for code in input.lines() {
        'len: for len in 1..=code.len() {
            let mut possible_instructions = vec!['?'; len];

            for (i, c) in code.char_indices() {
                match c {
                    '?' => continue,
                    c => {
                        if possible_instructions[i % len] == '?' {
                            possible_instructions[i % len] = c;
                        } else if possible_instructions[i % len] != c {
                            continue 'len;
                        }
                    }
                }
            }

            total += len;
            break;
        }
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let code = input.replace('\n', "");
    'len: for len in 1..=code.len() {
        let mut possible_instructions = vec!['?'; len];

        for (i, c) in code.char_indices() {
            match c {
                '?' => continue,
                c => {
                    if possible_instructions[i % len] == '?' {
                        possible_instructions[i % len] = c;
                    } else if possible_instructions[i % len] != c {
                        continue 'len;
                    }
                }
            }
        }

        return Some(len as u64);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
