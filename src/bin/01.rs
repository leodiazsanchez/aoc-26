use std::collections::HashMap;

advent_of_code::solution!(1);

fn calc(input: &str, part_two: bool) -> Option<u64> {
    let mut map: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let n = line.parse::<u64>().ok()?;
        *map.entry(n).or_default() += 1;
    }

    let mut count_vec: Vec<_> = map.iter().collect();

    if part_two {
        count_vec.sort_by(|a, b| a.1.cmp(b.1));
    } else {
        count_vec.sort_by(|a, b| b.1.cmp(a.1));
    }

    Some(*count_vec[0].0 * count_vec[1].0 * count_vec[2].0)
}

pub fn part_one(input: &str) -> Option<u64> {
    calc(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    calc(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
