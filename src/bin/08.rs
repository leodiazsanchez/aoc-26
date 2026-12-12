advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();

    let seed = lines.next()?.split_once(':')?.1.trim();
    let start: usize = lines.next()?.split_once(':')?.1.trim().parse().ok()?;
    let length: usize = lines.next()?.split_once(':')?.1.trim().parse().ok()?;

    let mut password = seed.to_string();
    let mut p = 1;

    while password.len() < start + length - 1 {
        let next: String = password[p - 1..p * 2 - 1]
            .chars()
            .rev()
            .collect();

        password.push_str(&next);
        p += 1;
    }

    let result = &password[start - 1..start + length - 1];

    Some(result.to_string())
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
