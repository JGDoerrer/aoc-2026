use std::collections::HashSet;

use advent_of_code::grid::Grid;

advent_of_code::solution!(9);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Obstacle,
    Empty,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Cell {
    fn blocked_directions(&self) -> &[Direction] {
        match self {
            Cell::Obstacle => &[
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ],
            Cell::Empty => &[],
            Cell::Vertical => &[Direction::Left, Direction::Right],
            Cell::Horizontal => &[Direction::Up, Direction::Down],
            Cell::DownRight => &[Direction::Up, Direction::Left],
            Cell::DownLeft => &[Direction::Up, Direction::Right],
            Cell::UpRight => &[Direction::Down, Direction::Left],
            Cell::UpLeft => &[Direction::Down, Direction::Right],
        }
    }

    fn connected_directions(&self) -> &[Direction] {
        match self {
            Cell::Obstacle => &[],
            Cell::Empty => &[],
            Cell::Horizontal => &[Direction::Left, Direction::Right],
            Cell::Vertical => &[Direction::Up, Direction::Down],
            Cell::UpLeft => &[Direction::Up, Direction::Left],
            Cell::UpRight => &[Direction::Up, Direction::Right],
            Cell::DownLeft => &[Direction::Down, Direction::Left],
            Cell::DownRight => &[Direction::Down, Direction::Right],
        }
    }

    fn possible_cells(
        up: Cell,
        down: Cell,
        left: Cell,
        right: Cell,
        blocked_dir: Option<Direction>,
    ) -> impl Iterator<Item = Cell> {
        let mut blocked = vec![];
        blocked.extend(blocked_dir);
        let mut connections = vec![];

        if up.blocked_directions().contains(&Direction::Down) {
            blocked.push(Direction::Up);
        }
        if down.blocked_directions().contains(&Direction::Up) {
            blocked.push(Direction::Down);
        }
        if left.blocked_directions().contains(&Direction::Right) {
            blocked.push(Direction::Left);
        }
        if right.blocked_directions().contains(&Direction::Left) {
            blocked.push(Direction::Right);
        }

        if up.connected_directions().contains(&Direction::Down) {
            connections.push(Direction::Up);
        }
        if down.connected_directions().contains(&Direction::Up) {
            connections.push(Direction::Down);
        }
        if left.connected_directions().contains(&Direction::Right) {
            connections.push(Direction::Left);
        }
        if right.connected_directions().contains(&Direction::Left) {
            connections.push(Direction::Right);
        }

        [
            Cell::Vertical,
            Cell::Horizontal,
            Cell::DownRight,
            Cell::DownLeft,
            Cell::UpRight,
            Cell::UpLeft,
        ]
        .into_iter()
        .filter(move |c| {
            blocked
                .iter()
                .all(|b| !c.connected_directions().contains(&b))
                && connections
                    .iter()
                    .all(|b| c.connected_directions().contains(b))
        })
    }
}

fn fill_grid(grid: &mut Grid<Cell>) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();

    let mut changed = true;
    while changed {
        changed = false;

        for row in 0..grid.height() {
            for col in 0..grid.width() {
                let cell = grid[(row, col)];

                match cell {
                    Cell::Empty => {}
                    _ => continue,
                }

                let possible_cells: Vec<Cell> = possible_cells(grid, (row, col), None).collect();

                let new_cell = if possible_cells.len() == 1 {
                    Some(possible_cells[0])
                } else {
                    None
                };

                if let Some(new) = new_cell {
                    grid[(row, col)] = new;
                    changed = true;

                    // grid.print(|c| match c {
                    //     Cell::Obstruction => '#',
                    //     Cell::Empty => '.',
                    //     Cell::Vertical => '|',
                    //     Cell::Horizontal => '-',
                    //     Cell::DownRight => 'F',
                    //     Cell::DownLeft => '7',
                    //     Cell::UpRight => 'L',
                    //     Cell::UpLeft => 'J',
                    // });
                    // println!()
                    positions.push((row, col));
                }
            }
        }
    }
    positions
}

fn loop_len(grid: &Grid<Cell>, pos: (usize, usize)) -> usize {
    let mut visited = HashSet::new();

    let mut stack = Vec::new();

    for dir in grid[pos].connected_directions() {
        let next_pos = match dir {
            Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
            Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
            Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
            Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
        };

        stack.push(next_pos);
    }
    visited.insert(pos);

    while let Some((pos, from)) = stack.pop() {
        let cell = grid[pos];

        if matches!(cell, Cell::Empty | Cell::Obstacle) {
            return 0;
        }

        if !visited.insert(pos) {
            return visited.len();
        }

        for dir in cell.connected_directions() {
            if *dir == from {
                continue;
            }
            let next_pos = match dir {
                Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
                Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
                Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
                Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
            };

            stack.push(next_pos);
        }
    }

    0
}

fn strand_ends(grid: &Grid<Cell>, pos: (usize, usize)) -> Option<[(usize, usize); 2]> {
    let mut visited = HashSet::new();

    let mut stack = Vec::new();

    for dir in grid[pos].connected_directions() {
        let next_pos = match dir {
            Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
            Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
            Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
            Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
        };

        stack.push(next_pos);
    }
    visited.insert(pos);

    let mut ends_found = 0;
    let mut ends = [(usize::MAX, usize::MAX); 2];

    while let Some((pos, from)) = stack.pop() {
        let cell = grid[pos];

        if matches!(cell, Cell::Empty) {
            ends[ends_found] = pos;
            ends_found += 1;

            if ends_found == 2 {
                return Some(ends);
            } else {
                continue;
            }
        }

        if !visited.insert(pos) {
            return None;
        }

        for dir in cell.connected_directions() {
            if *dir == from {
                continue;
            }
            let next_pos = match dir {
                Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
                Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
                Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
                Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
            };

            stack.push(next_pos);
        }
    }

    None
}

fn strand(grid: &Grid<Cell>, pos: (usize, usize)) -> HashSet<(usize, usize)> {
    let mut visited = HashSet::new();

    let mut stack = Vec::new();

    for dir in grid[pos].connected_directions() {
        let next_pos = match dir {
            Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
            Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
            Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
            Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
        };

        stack.push(next_pos);
    }
    visited.insert(pos);

    while let Some((pos, from)) = stack.pop() {
        let cell = grid[pos];

        if matches!(cell, Cell::Empty) {
            continue;
        }

        if !visited.insert(pos) {
            return visited;
        }

        for dir in cell.connected_directions() {
            if *dir == from {
                continue;
            }
            let next_pos = match dir {
                Direction::Up => ((pos.0 - 1, pos.1), Direction::Down),
                Direction::Down => ((pos.0 + 1, pos.1), Direction::Up),
                Direction::Left => ((pos.0, pos.1 - 1), Direction::Right),
                Direction::Right => ((pos.0, pos.1 + 1), Direction::Left),
            };

            stack.push(next_pos);
        }
    }

    visited
}

fn possible_cells(
    grid: &Grid<Cell>,
    (row, col): (usize, usize),
    blocked_dir: Option<Direction>,
) -> impl Iterator<Item = Cell> {
    let up = if row == 0 {
        Cell::Obstacle
    } else {
        grid[(row - 1, col)]
    };
    let down = if row == grid.height() - 1 {
        Cell::Obstacle
    } else {
        grid[(row + 1, col)]
    };
    let left = if col == 0 {
        Cell::Obstacle
    } else {
        grid[(row, col - 1)]
    };
    let right = if col == grid.width() - 1 {
        Cell::Obstacle
    } else {
        grid[(row, col + 1)]
    };

    Cell::possible_cells(up, down, left, right, blocked_dir)
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = Grid::parse(input, |c| match c {
        '#' => Cell::Obstacle,
        '.' => Cell::Empty,
        '|' => Cell::Vertical,
        '-' => Cell::Horizontal,
        'F' => Cell::DownRight,
        '7' => Cell::DownLeft,
        'L' => Cell::UpRight,
        'J' => Cell::UpLeft,
        _ => unreachable!(),
    })?;

    let mut changed = true;
    while changed {
        changed = false;

        for row in 0..grid.height() {
            for col in 0..grid.width() {
                let cell = grid[(row, col)];

                match cell {
                    Cell::Empty => {}
                    _ => continue,
                }

                let up_blocked = if row == 0 {
                    true
                } else {
                    matches!(
                        grid[(row - 1, col)],
                        Cell::Obstacle | Cell::Horizontal | Cell::UpLeft | Cell::UpRight
                    )
                };

                let down_blocked = if row == grid.height() - 1 {
                    true
                } else {
                    matches!(
                        grid[(row + 1, col)],
                        Cell::Obstacle | Cell::Horizontal | Cell::DownRight | Cell::DownLeft
                    )
                };

                let left_blocked = if col == 0 {
                    true
                } else {
                    matches!(
                        grid[(row, col - 1)],
                        Cell::Obstacle | Cell::Vertical | Cell::UpLeft | Cell::DownLeft
                    )
                };

                let right_blocked = if col == grid.width() - 1 {
                    true
                } else {
                    matches!(
                        grid[(row, col + 1)],
                        Cell::Obstacle | Cell::Vertical | Cell::UpRight | Cell::DownRight
                    )
                };

                let needs_up = if row == 0 {
                    false
                } else {
                    matches!(
                        grid[(row - 1, col)],
                        Cell::Vertical | Cell::DownLeft | Cell::DownRight
                    )
                };

                let needs_down = if row == grid.height() - 1 {
                    false
                } else {
                    matches!(
                        grid[(row + 1, col)],
                        Cell::Vertical | Cell::UpLeft | Cell::UpRight
                    )
                };

                let needs_left = if col == 0 {
                    false
                } else {
                    matches!(
                        grid[(row, col - 1)],
                        Cell::Horizontal | Cell::UpRight | Cell::DownRight
                    )
                };

                let needs_right = if col == grid.width() - 1 {
                    false
                } else {
                    matches!(
                        grid[(row, col + 1)],
                        Cell::Horizontal | Cell::UpLeft | Cell::DownLeft
                    )
                };

                let new_cell = if up_blocked && down_blocked {
                    Some(Cell::Horizontal)
                } else if up_blocked && left_blocked {
                    Some(Cell::DownRight)
                } else if up_blocked && right_blocked {
                    Some(Cell::DownLeft)
                } else if left_blocked && right_blocked {
                    Some(Cell::Vertical)
                } else if left_blocked && down_blocked {
                    Some(Cell::UpRight)
                } else if right_blocked && down_blocked {
                    Some(Cell::UpLeft)
                } else if needs_up && needs_down {
                    Some(Cell::Vertical)
                } else if needs_up && needs_left {
                    Some(Cell::UpLeft)
                } else if needs_up && needs_right {
                    Some(Cell::UpRight)
                } else if needs_left && needs_right {
                    Some(Cell::Horizontal)
                } else if needs_left && needs_down {
                    Some(Cell::DownLeft)
                } else if needs_right && needs_down {
                    Some(Cell::DownRight)
                } else {
                    None
                };

                if let Some(new) = new_cell {
                    grid[(row, col)] = new;
                    changed = true;
                }
            }
        }
    }

    Some(grid.position_values().map(|((row, col), cell)| match cell {
        Cell::Obstacle => 0,
        Cell::Empty => 0,
        Cell::Vertical => 2,
        Cell::Horizontal => 3,
        Cell::DownRight => 5,
        Cell::DownLeft => 7,
        Cell::UpRight => 11,
        Cell::UpLeft => 13,
    } * (row as u64+1 + col as u64 * 1000)).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = Grid::parse(input, |c| match c {
        '#' => Cell::Obstacle,
        '.' => Cell::Empty,
        '|' => Cell::Vertical,
        '-' => Cell::Horizontal,
        'F' => Cell::DownRight,
        '7' => Cell::DownLeft,
        'L' => Cell::UpRight,
        'J' => Cell::UpLeft,
        _ => unreachable!(),
    })?;

    let obstacles = grid.find(&Cell::Obstacle).count();

    fill_grid(&mut grid);

    let mut stack = vec![(grid, 0, 0)];

    'grid: while let Some((grid, cell_index, grid_index)) = stack.last_mut() {
        let Some((row, col)) = grid.find(&Cell::Empty).nth(*grid_index) else {
            stack.pop();
            continue;
        };

        let Some(cell) = possible_cells(grid, (row, col), None)
            .skip(*cell_index)
            .next()
        else {
            *cell_index = 0;
            *grid_index += 1;
            continue;
        };

        let mut grid = grid.clone();
        grid[(row, col)] = cell;

        let mut visited = HashSet::new();

        for row in 0..grid.height() {
            for col in 0..grid.width() {
                if visited.contains(&(row, col)) {
                    continue;
                }

                let strand = strand(&grid, (row, col));
                visited.extend(strand);

                let Some(ends) = strand_ends(&grid, (row, col)) else {
                    continue;
                };

                if ends[0].0 == ends[1].0 + 1 && ends[0].1 == ends[1].1 {
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[0], Some(Direction::Up)).collect();
                    if cells.len() == 1 {
                        grid[ends[0]] = cells[0];
                    }
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[1], Some(Direction::Down)).collect();
                    if cells.len() == 1 {
                        grid[ends[1]] = cells[0];
                    }
                }

                if ends[0].0 + 1 == ends[1].0 && ends[0].1 == ends[1].1 {
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[0], Some(Direction::Down)).collect();
                    if cells.len() == 1 {
                        grid[ends[0]] = cells[0];
                    }
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[1], Some(Direction::Up)).collect();
                    if cells.len() == 1 {
                        grid[ends[1]] = cells[0];
                    }
                }

                if ends[0].1 == ends[1].1 + 1 && ends[0].0 == ends[1].0 {
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[0], Some(Direction::Left)).collect();
                    if cells.len() == 1 {
                        grid[ends[0]] = cells[0];
                    }
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[1], Some(Direction::Right)).collect();
                    if cells.len() == 1 {
                        grid[ends[1]] = cells[0];
                    }
                }

                if ends[0].1 + 1 == ends[1].1 && ends[0].0 == ends[1].0 {
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[0], Some(Direction::Right)).collect();
                    if cells.len() == 1 {
                        grid[ends[0]] = cells[0];
                    }
                    let cells: Vec<_> =
                        possible_cells(&grid, ends[1], Some(Direction::Left)).collect();
                    if cells.len() == 1 {
                        grid[ends[1]] = cells[0];
                    }
                }
            }
        }

        grid.print(|c| match c {
            Cell::Obstacle => '#',
            Cell::Empty => '.',
            Cell::Vertical => '|',
            Cell::Horizontal => '-',
            Cell::DownRight => 'F',
            Cell::DownLeft => '7',
            Cell::UpRight => 'L',
            Cell::UpLeft => 'J',
        });
        println!();

        let new_cells = fill_grid(&mut grid);

        for cell in new_cells {
            let loop_len = loop_len(&grid, cell);

            if loop_len == grid.area() - obstacles {
                stack = vec![(grid, 0, 0)];
                break 'grid;
            }
            if loop_len > 0 {
                *cell_index += 1;
                continue 'grid;
            }
        }

        for (row, col) in grid.find(&Cell::Empty) {
            if possible_cells(&grid, (row, col), None).count() == 0 {
                *cell_index += 1;
                continue 'grid;
            }
        }

        stack.push((grid, 0, 0));
        dbg!(stack.len());
    }

    let grid = stack.into_iter().last().unwrap().0;

    grid.print(|c| match c {
        Cell::Obstacle => '#',
        Cell::Empty => '.',
        Cell::Vertical => '|',
        Cell::Horizontal => '-',
        Cell::DownRight => 'F',
        Cell::DownLeft => '7',
        Cell::UpRight => 'L',
        Cell::UpLeft => 'J',
    });

    Some(grid.position_values().map(|((row, col), cell)| match cell {
        Cell::Obstacle => 0,
        Cell::Empty => 0,
        Cell::Vertical => 2,
        Cell::Horizontal => 3,
        Cell::DownRight => 5,
        Cell::DownLeft => 7,
        Cell::UpRight => 11,
        Cell::UpLeft => 13,
    } * (row as u64+1 + col as u64 * 1000)).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }
}
