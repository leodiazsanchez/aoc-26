advent_of_code::solution!(2);

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const SORT_ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn calc_distance(input: &[char]) -> u64 {
    let mut distance = 0;
    let mut pointer = 0;

    for &c in input {
        let target = WAYPOINTS.iter().position(|&w| w == c).unwrap();

        let steps = (target + 6 - pointer) % 6;

        distance += if steps == 0 { 6 } else { steps };

        pointer = target;
    }

    distance as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let chars: Vec<char> = input.chars().collect();
    Some(calc_distance(&chars))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_key(|c| SORT_ORDER.iter().position(|&w| w == *c).unwrap());

    Some(calc_distance(&chars))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }
}
