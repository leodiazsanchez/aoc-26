use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(5);

enum Operation {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Oct,
    Backspace,
}

fn apply_operation(op: &Operation, num: u64) -> u64 {
    match op {
        Operation::Number(n) => {
            if num == 0 {
                *n
            } else {
                let digits = if *n == 0 { 1 } else { n.ilog10() + 1 };
                num * 10_u64.pow(digits) + *n
            }
        }
        Operation::Multiply(n) => num * *n,
        Operation::Divide(n) => num / *n,
        Operation::Replace(from, to) => {
            if num == 0 {
                return if *from == 0 { *to as u64 } else { 0 };
            }

            let mut tmp = num;
            let mut res = 0;
            let mut place = 1;

            while tmp > 0 {
                let last = (tmp % 10) as u8;
                let digit = if last == *from { *to } else { last } as u64;
                res += digit * place;
                place *= 10;
                tmp /= 10;
            }
            res
        }
        Operation::Oct => format!("{:o}", num).parse().unwrap(),
        Operation::Backspace => num / 10,
    }
}

fn parse_operation(op: &str) -> Option<Operation> {
    let op = op.strip_prefix('[')?.strip_suffix(']')?;
    match op {
        "oct" => Some(Operation::Oct),
        "bksp" => Some(Operation::Backspace),
        s if s.starts_with('*') => Some(Operation::Multiply(s[1..].parse().ok()?)),
        s if s.starts_with('/') => Some(Operation::Divide(s[1..].parse().ok()?)),
        s if s.contains("->") => {
            let (a, b) = s.split_once("->")?;
            Some(Operation::Replace(a.parse().ok()?, b.parse().ok()?))
        }
        s => Some(Operation::Number(s.parse().ok()?)),
    }
}

fn backtrack(
    ops: &[Operation],
    remaining_steps: usize,
    current_value: u64,
    seen: &mut HashSet<u64>,
) {
    seen.insert(current_value);

    if remaining_steps == 0 {
        return;
    }

    for op in ops {
        let next_value = apply_operation(op, current_value);
        backtrack(ops, remaining_steps - 1, next_value, seen);
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops: Vec<_> = input
        .split_whitespace()
        .map(|s| parse_operation(s).unwrap())
        .collect();

    let mut seen = HashSet::new();
    backtrack(&ops, 3, 0, &mut seen);

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops: Vec<_> = input
        .split_whitespace()
        .map(|s| parse_operation(s).unwrap())
        .collect();

    let mut visited = [false; 10_000];
    let mut queue = VecDeque::new();

    visited[0] = true;
    queue.push_back(0usize);

    while let Some(current) = queue.pop_front() {
        for op in &ops {
            let next = apply_operation(op, current as u64);
            if next <= 9999 {
                let idx = next as usize;
                if !visited[idx] {
                    visited[idx] = true;
                    queue.push_back(idx);
                }
            }
        }
    }

    let sum = visited
        .iter()
        .enumerate()
        .filter_map(|(num, &reached)| if reached { Some(num as u64) } else { None })
        .sum();

    Some(sum)
}
