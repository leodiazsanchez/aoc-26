
use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

fn parse_graph(lines: Vec<&str>) -> HashMap<u64, Vec<u64>> {
    let mut graph: HashMap<u64, Vec<u64>> = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split("-").collect();

        let id: u64 = parts[0].parse().unwrap();

        for connection in parts[1].split(",") {
            let neighbor: u64 = connection.parse().unwrap();

            graph.entry(id).or_default().push(neighbor);
            graph.entry(neighbor).or_default().push(id);
        }
    }

    graph
}

fn bfs(graph: &HashMap<u64, Vec<u64>>, start: u64) -> u64 {
    let mut sum = 0;
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(start);
    queue.push_back((start, 0u64));

    while let Some((node, distance)) = queue.pop_front() {
        sum += distance;

        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if visited.insert(neighbor) {
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }
    }

    sum
}

pub fn part_one(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.lines().collect();
    let graph = parse_graph(lines);

    let mut best = (u64::MAX, 0);

    for &node in graph.keys() {
        let distance_sum = bfs(&graph, node);

        if distance_sum < best.0 {
            best = (distance_sum, node);
        }
    }

    Some(best.1)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(
            &advent_of_code::template::read_file("examples", DAY)
        );
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(
            &advent_of_code::template::read_file("examples", DAY)
        );
        assert_eq!(result, None);
    }
}
