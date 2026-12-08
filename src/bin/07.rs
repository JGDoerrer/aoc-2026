use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

advent_of_code::solution!(7);

#[derive(Debug, PartialEq, Clone, Copy, Hash, Eq)]
pub struct Coord(i64, i64);

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

pub fn part_one(input: &str) -> Option<Coord> {
    let mut coords = HashMap::new();

    for line in input.lines() {
        if let Some((name, coord)) = line.split_once(" is at ") {
            let (x, y) = coord.split_once(",").unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            coords.insert(name, Coord(x, y));
        }
    }

    let mut changed = true;
    while changed {
        changed = false;

        for line in input.lines() {
            if let Some((start, from)) = line.split_once(" from ") {
                let (name, diff) = start.split_once(" is ").unwrap();
                let (x, y) = diff.split_once(",").unwrap();
                let x: i64 = x.parse().unwrap();
                let y: i64 = y.parse().unwrap();

                if let Some(from) = coords.get(from) {
                    if coords.insert(name, Coord(from.0 + x, from.1 + y)).is_none() {
                        changed = true;
                    }
                }
            } else if let Some((name, end)) = line.split_once(" is between ") {
                let (a, b) = end.split_once(" and ").unwrap();

                if let Some(a) = coords.get(a) {
                    if let Some(b) = coords.get(b) {
                        let coord = Coord((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                        if coords.insert(name, coord).is_none() {
                            changed = true;
                        }
                    }
                }
            }
        }
    }

    coords.get(&"SHOVEL").cloned()
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum Line<'a> {
    From(&'a str, Coord, &'a str),
    Between(&'a str, &'a str, &'a str),
}

pub fn part_two(input: &str) -> Option<Coord> {
    let mut coords = HashMap::new();
    let mut lines = Vec::new();

    for line in input.lines() {
        if let Some((name, coord)) = line.split_once(" is at ") {
            let (x, y) = coord.split_once(",").unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            coords.insert(name, Coord(x, y));
        } else if let Some((start, from)) = line.split_once(" from ") {
            let (name, diff) = start.split_once(" is ").unwrap();
            let (x, y) = diff.split_once(",").unwrap();
            let x: i64 = x.parse().unwrap();
            let y: i64 = y.parse().unwrap();

            lines.push(Line::From(name, Coord(x, y), from));
            lines.push(Line::From(from, Coord(-x, -y), name));
        } else if let Some((name, end)) = line.split_once(" is between ") {
            let (a, b) = end.split_once(" and ").unwrap();

            lines.push(Line::Between(name, a, b));
        }
    }

    let mut changed = true;
    while changed {
        changed = false;

        for i in (0..lines.len()).rev() {
            let line = &lines[i];
            match line {
                Line::From(name, Coord(x, y), from) => {
                    if name == from {
                        dbg!(line);
                        lines.remove(i);
                        continue;
                    }

                    if let Some(from) = coords.get(from) {
                        if coords.insert(name, Coord(from.0 + x, from.1 + y)).is_none() {
                            lines.remove(i);
                            changed = true;
                        }
                    } else {
                        if let Some(Line::From(name, _, other)) = lines
                            .iter()
                            .find(|l| match l {
                                Line::From(a, Coord(x1, y1), b) => {
                                    a == name && x1 == x && y1 == y && b != name
                                }
                                _ => false,
                            })
                            .cloned()
                        {
                            let (name, other) = if name.len() < other.len() {
                                (name, other)
                            } else {
                                (other, name)
                            };
                            lines.iter_mut().for_each(|l| match l {
                                Line::From(a, _, b) => {
                                    if *a == other {
                                        *a = name;
                                    }
                                    if *b == other {
                                        *b = name;
                                    }
                                }
                                Line::Between(a, b, c) => {
                                    if *a == other {
                                        *a = name;
                                    }
                                    if *b == other {
                                        *b = name;
                                    }
                                    if *c == other {
                                        *c = name;
                                    }
                                }
                            });
                        }
                    }
                }
                Line::Between(name, a, b) => {
                    if let Some(a) = coords.get(a) {
                        if let Some(b) = coords.get(b) {
                            let coord = Coord((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                            if coords.insert(name, coord).is_none() {
                                lines.remove(i);
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
    }

    let mut relevant_names = HashSet::new();
    relevant_names.insert("X");
    let mut relevant_lines = HashSet::new();

    for _ in 0..100 {
        let next: Vec<_> = lines
            .iter()
            .filter(|line| match line {
                Line::From(name, _, from) => relevant_names.contains(name),
                Line::Between(a, b, c) => {
                    relevant_names.contains(a)
                        || relevant_names.contains(b)
                        || relevant_names.contains(c)
                }
            })
            .cloned()
            .collect();

        relevant_names.extend(next.iter().flat_map(|line| match line {
            Line::From(a, _, b) => vec![a, b],
            Line::Between(a, b, c) => vec![a, b, c],
        }));

        relevant_lines.extend(next);
    }
    dbg!(&relevant_lines, &relevant_names);

    coords.get(&"X").cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coord(10185, 13797)));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
