use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let ops = get_ops(input);
    let mut visited: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    visited.insert(0);
    queue.push_back(0);
    for _ in 0..3 {
        let length = queue.len();
        for _ in 0..length {
            let cur = queue.pop_front().unwrap();
            for op in &ops {
                let next = op(cur);
                if visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
    }
    Some(visited.iter().sum::<usize>() as u64)
}

fn get_ops(input: &str) -> Vec<Box<dyn Fn(usize) -> usize + '_ >> {
    let mut ops: Vec<Box<dyn Fn(usize) -> usize>> = Vec::new();
    let mut start: usize = 0;
    for (i, c) in input.chars().enumerate() {
        if c == ']' {
            let sub = &input[start..i];
            if sub.contains("*") {
                let num: usize = sub[1..].parse().unwrap();
                ops.push(Box::new(move |x| x * num))
            } else if sub.contains("/") {
                let num: usize = sub[1..].parse().unwrap();
                ops.push(Box::new(move |x| x / num))
            } else if sub.contains("->") {
                let idx = sub.find('-').unwrap();
                ops.push(Box::new(move |x: usize| {
                    let s = x.to_string();
                    let s = s.replace(&sub[..idx], &sub[idx + 2..]);
                    s.parse().unwrap()
                }))
            } else if sub == "oct" {
                ops.push(Box::new(move |mut x| {
                    let mut val8 = 1;
                    while 8 * val8 <= x {
                        val8 *= 8;
                    }
                    let mut oct_x = 0;
                    while val8 > 0 {
                        oct_x *= 10;
                        let digit = x / val8;
                        oct_x += digit;
                        x -= val8 * digit;
                        val8 /= 8
                    }
                    oct_x
                }))
            } else if sub == "bksp" {
                ops.push(Box::new(move |x: usize| x / 10))
            } else {
                // append the number
                let num: usize = sub.parse().unwrap();
                ops.push(Box::new(move |x| {
                    x * 10usize.pow(num.checked_ilog10().unwrap_or(0) + 1) + num
                }));
            }
        } else if c == '[' {
            start = i + 1;
        }
    }
    ops
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops = get_ops(&input);
    let mut visited: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    visited.insert(0);
    queue.push_back(0);
    while queue.len() > 0 {
        let length = queue.len();
        for _ in 0..length {
            let cur = queue.pop_front().unwrap();
            for op in &ops {
                let next = op(cur);
                if next <= 9999 { // 4 digits max
                    if visited.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
        }
    }
    Some(visited.iter().sum::<usize>() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
