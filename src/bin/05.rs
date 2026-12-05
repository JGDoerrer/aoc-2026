use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    pub fn apply(&self, input: usize) -> usize {
        match self {
            Button::Append(x) => input * 10 + x,
            Button::Mul(x) => input * x,
            Button::Div(x) => input / x,
            Button::Replace(a, b) => {
                let mut input = input;
                let mut output = 0;
                let mut pow = 1;

                if input == 0 && *a == 0 {
                    return *b;
                }

                while input > 0 {
                    let digit = input % 10;
                    input /= 10;
                    if digit == *a {
                        output += pow * b;
                    } else {
                        output += pow * digit;
                    }
                    pow *= 10;
                }

                output
            }
            Button::Octal => {
                let mut input = input;
                let mut pow = 1;
                let mut output = 0;

                while input > 0 {
                    let digit = input % 8;
                    input /= 8;

                    output += pow * digit;
                    pow *= 10;
                }

                output
            }
            Button::Backspace => input / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|b| {
            let b = &b[1..b.len() - 1];
            if b.len() == 1 {
                Button::Append(b.parse().unwrap())
            } else if b.starts_with('*') {
                Button::Mul(b[1..].parse().unwrap())
            } else if b.starts_with('/') {
                Button::Div(b[1..].parse().unwrap())
            } else if &b[1..=2] == "->" {
                Button::Replace(b[0..1].parse().unwrap(), b[3..4].parse().unwrap())
            } else if b == "oct" {
                Button::Octal
            } else if b == "bksp" {
                Button::Backspace
            } else {
                unreachable!()
            }
        })
        .collect();

    let mut values = HashSet::new();
    values.insert(0);

    for _ in 0..3 {
        let mut new_values = values.clone();

        for value in values {
            for button in &buttons {
                new_values.insert(button.apply(value));
            }
        }

        values = new_values;
    }

    Some(values.into_iter().map(|v| v as u64).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|b| {
            let b = &b[1..b.len() - 1];
            if b.len() == 1 {
                Button::Append(b.parse().unwrap())
            } else if b.starts_with('*') {
                Button::Mul(b[1..].parse().unwrap())
            } else if b.starts_with('/') {
                Button::Div(b[1..].parse().unwrap())
            } else if &b[1..=2] == "->" {
                Button::Replace(b[0..1].parse().unwrap(), b[3..4].parse().unwrap())
            } else if b == "oct" {
                Button::Octal
            } else if b == "bksp" {
                Button::Backspace
            } else {
                unreachable!()
            }
        })
        .collect();

    let mut values = HashSet::new();
    values.insert(0);

    let mut changed = true;
    while changed {
        changed = false;

        let mut new_values = values.clone();

        for value in values {
            for button in &buttons {
                let new_value = button.apply(value);

                if new_value < 10000 && new_values.insert(new_value) {
                    changed = true;
                }
            }
        }

        values = new_values;
    }

    Some(values.into_iter().map(|v| v as u64).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }

    #[test]
    fn test_replace() {
        let result = Button::Replace(1, 8).apply(101);
        assert_eq!(result, 808);
        let result = Button::Replace(0, 8).apply(0);
        assert_eq!(result, 8);
    }

    #[test]
    fn test_octal() {
        let result = Button::Octal.apply(123);
        assert_eq!(result, 173);
        let result = Button::Octal.apply(173);
        assert_eq!(result, 255);
    }
}
