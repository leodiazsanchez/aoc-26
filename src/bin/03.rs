use std::collections::HashSet;

advent_of_code::solution!(3);

#[derive(Hash, Eq, PartialEq, Clone, Copy)]
struct Point {
    r: isize,
    c: isize,
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut count: u64 = 0;

    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell != '#' {
                continue;
            }

            for x in 1.. {
                if i + x >= grid.len()
                    || j + x >= row.len()
                {
                    break;
                }

                let top_right = grid[i][j + x];
                let bottom_left = grid[i + x][j];
                let bottom_right = grid[i + x][j + x];

                if top_right == '#'
                    && bottom_left == '#'
                    && bottom_right == '#'
                {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}
pub fn part_two(input: &str) -> Option<u64> {
    let mut count: u64 = 0;
    let mut points: HashSet<Point> = HashSet::new();

    for (i, line) in input.lines().enumerate() {
        for (j, cell) in line.chars().enumerate() {
            if cell == '#' {
                points.insert(Point {
                    r: i as isize,
                    c: j as isize,
                });
            }
        }
    }

    let point_list: Vec<Point> = points.iter().copied().collect();

    for &p1 in &point_list {
        for &p2 in &point_list {
            let dr = p2.r - p1.r;
            let dc = p2.c - p1.c; 

            if dr > 0 && dc >= 0 {
                let p3 = Point {
                    r: p1.r - dc,
                    c: p1.c + dr,
                };
                let p4 = Point {
                    r: p2.r - dc,
                    c: p2.c + dr,
                };

                if points.contains(&p3) && points.contains(&p4) {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
