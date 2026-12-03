use advent_of_code::grid::Grid;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = Grid::parse(input, |c| match c {
        '.' => false,
        '#' => true,
        _ => unreachable!(),
    })?;

    let mut squares = 0;
    for side_length in 1..=grid.width() {
        for x in 0..=grid.width() - side_length {
            for y in 0..=grid.height() - side_length {
                if grid.get((x, y)).is_some_and(|v| *v)
                    && grid.get((x + side_length, y)).is_some_and(|v| *v)
                    && grid.get((x, y + side_length)).is_some_and(|v| *v)
                    && grid
                        .get((x + side_length, y + side_length))
                        .is_some_and(|v| *v)
                {
                    squares += 1;
                }
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = Grid::parse(input, |c| match c {
        '.' => false,
        '#' => true,
        _ => unreachable!(),
    })?;

    let mut squares = 0;
    for side_length_x in 1..=grid.width() {
        for side_length_y in 0..=grid.width() {
            for x in side_length_y..=grid.width() - side_length_x {
                for y in 0..=grid.height() - side_length_y {
                    if x + side_length_x < side_length_y {
                        continue;
                    }

                    if grid.get((x, y)).is_some_and(|v| *v)
                        && grid
                            .get((x + side_length_x, y + side_length_y))
                            .is_some_and(|v| *v)
                        && grid
                            .get((x - side_length_y, y + side_length_x))
                            .is_some_and(|v| *v)
                        && grid
                            .get((
                                x + side_length_x - side_length_y,
                                y + side_length_y + side_length_x,
                            ))
                            .is_some_and(|v| *v)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
