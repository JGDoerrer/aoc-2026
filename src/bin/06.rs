use std::collections::HashSet;

use advent_of_code::grid::Grid;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut adjacency = Vec::new();

    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from: usize = from.parse().unwrap();
        let to = to.split(',').map(|to| to.parse::<usize>().unwrap());

        for id in to {
            if adjacency.len() <= id {
                adjacency.resize(id + 1, Vec::new());
            }
            if adjacency.len() <= from {
                adjacency.resize(from + 1, Vec::new());
            }

            adjacency[id].push(from);
            adjacency[from].push(id);
        }
    }

    let corners: Vec<_> = adjacency
        .iter()
        .enumerate()
        .filter(|(_, ad)| ad.len() == 2)
        .map(|(i, _)| i)
        .collect();

    let mut visited = HashSet::new();
    for c in &corners {
        visited.insert(*c);
    }

    let mut front = corners;
    while front.len() != 1 {
        let mut next = Vec::new();

        for id in front {
            for to in adjacency[id].iter().copied() {
                if visited.insert(to) {
                    next.push(to);
                }
            }
        }

        front = next;
    }

    Some(front[0] as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut adjacency = Vec::new();

    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from: usize = from.parse().unwrap();
        let to = to.split(',').map(|to| to.parse::<usize>().unwrap());

        for id in to {
            if adjacency.len() <= id {
                adjacency.resize(id + 1, Vec::new());
            }
            if adjacency.len() <= from {
                adjacency.resize(from + 1, Vec::new());
            }

            adjacency[id].push(from);
            adjacency[from].push(id);
        }
    }

    let side = adjacency.iter().filter(|a| !a.is_empty()).count().isqrt();
    let mut grid = Grid::new_filled(side, side, None);

    let corner = adjacency
        .iter()
        .enumerate()
        .find(|(_, ad)| ad.len() == 2)
        .map(|(i, _)| i)
        .unwrap();

    grid.set((0, 0), Some(corner));

    let ad = &adjacency[corner];

    grid.set((0, 1), Some(ad[0]));
    grid.set((1, 0), Some(ad[1]));

    for a in 2..side {
        for y in 1..a {
            let x = a - y;

            let ad_x = &adjacency[grid.get((x - 1, y)).unwrap().unwrap()];
            let ad_y = &adjacency[grid.get((x, y - 1)).unwrap().unwrap()];

            let other = grid.get((x - 1, y - 1)).unwrap().unwrap();
            let id = *ad_x
                .iter()
                .filter(|id| **id != other && ad_y.contains(*id))
                .next()
                .unwrap();

            grid.set((x, y), Some(id));
        }

        for edge in [(a, 0), (0, a)] {
            let id = grid
                .neighbours4(edge)
                .filter_map(|coord| grid.get(coord).map(|id| id.map(|id| (coord, id))))
                .flatten()
                .map(|(coord, id)| {
                    adjacency[id]
                        .iter()
                        .filter(|id| {
                            grid.neighbours4(coord)
                                .all(|n| grid.get(n).is_none_or(|n| n.is_none_or(|n| n != **id)))
                        })
                        .next()
                        .unwrap()
                })
                .next()
                .unwrap();

            grid.set(edge, Some(*id));
        }
    }
    grid.print(|id| id.map_or('?', |id| id.to_string().chars().next().unwrap()));

    for a in (1..side - 1).rev() {
        for y in 0..=a {
            let x = a - y;
            let x = side - 1 - x;
            let y = side - 1 - y;

            dbg!(x, y);
            let ad_x = &adjacency[grid.get((x - 1, y)).unwrap().unwrap()];
            let ad_y = &adjacency[grid.get((x, y - 1)).unwrap().unwrap()];

            let other = grid.get((x - 1, y - 1)).unwrap().unwrap();
            let id = *ad_x
                .iter()
                .filter(|id| **id != other && ad_y.contains(*id))
                .next()
                .unwrap();

            grid.set((x, y), Some(id));
        }
        grid.print(|id| id.map_or('?', |id| id.to_string().chars().next().unwrap()));
    }

    let corner = grid
        .neighbours4((side - 1, side - 1))
        .filter_map(|coord| grid.get(coord).map(|id| id.map(|id| (coord, id))))
        .flatten()
        .map(|(coord, id)| {
            adjacency[id]
                .iter()
                .filter(|id| {
                    grid.neighbours4(coord)
                        .all(|n| grid.get(n).is_none_or(|n| n.is_none_or(|n| n != **id)))
                })
                .next()
                .unwrap()
        })
        .next()
        .unwrap();
    grid.set((side - 1, side - 1), Some(*corner));
    grid.print(|id| id.map_or('?', |id| id.to_string().chars().next().unwrap()));

    let coords = [
        grid.find(&Some(1)).next().unwrap(),
        grid.find(&Some(2)).next().unwrap(),
        grid.find(&Some(3)).next().unwrap(),
    ]
    .map(|(a, b)| (a as f32, b as f32));
    let real_coords = if input.len() < 10 {
        [(11, 20), (10, 22), (12, 20)]
    } else {
        [(47, 30), (29, 59), (56, 35)]
    }
    .map(|(a, b)| (a as f32, b as f32));

    let target = if input.lines().count() < 10 { 7 } else { 2026 };
    let coords_target = grid.find(&Some(target)).next().unwrap();

    dbg!(coords, real_coords, coords_target);

    //             (a, b, 0)
    // (13,36,1) * (c, d, 0) = (47,30,1)
    //             (e, f, 1)
    // 47 = 13a + 36c + e
    // 30 = 13b + 36d + f

    //             (a, b, 0)
    // (31, 7,1) * (c, d, 0) = (29,59,1)
    //             (e, f, 1)
    // 29 = 31a + 7c + e
    // 59 = 31b + 7d + f

    //             (a, b, 0)
    // ( 4,31,1) * (c, d, 0) = (56,35,1)
    //             (e, f, 1)
    // 56 = 4a + 31c + e
    // 35 = 4b + 31d + f

    // 47 = 13a + 36c + e
    // 30 = 13b + 36d + f
    // 29 = 31a + 7c + e
    // 59 = 31b + 7d + f
    // 56 = 4a + 31c + e
    // 35 = 4b + 31d + f

    // 47 - 13a - 36c = e
    // 30 - 13b - 36d = f
    // -18 = 18a - 29c
    // 29 = 18b - 29d
    // 9 = -9a - 5c
    // 5 = -9b - 5d

    // 47 - 13a - 36c = e
    // 30 - 13b - 36d = f
    // (18 + 18a)/29 = c
    // (-29 + 18b)/29 = d
    // -1 = a
    // 0 = b

    // 60 = e
    // 66 = f
    // 0 = c
    // -1 = d
    // -1 = a
    // 0 = b

    //             (-1,  0, 0)
    // (29,13,1) * ( 0, -1, 0) = (31,53,1)
    //             (60, 66, 1)
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
