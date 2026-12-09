use std::collections::{HashSet, VecDeque};
use advent_of_code::get_nums_usize;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    // build adj list
    let mut adj: Vec<Vec<usize>> = vec![];
    for line in input.lines() {
        let nums = get_nums_usize(line);
        let a = nums[0];
        for b in &nums[1..] {
            if a >= adj.len() {
                adj.resize(a + 1, vec![]);
            }
            adj[a].push(*b);
            if *b >= adj.len() {
                adj.resize(b + 1, vec![]);
            }
            adj[*b].push(a);
        }
    }
    let n = adj.len() - 1;
    let mut q: VecDeque<usize> = VecDeque::new();
    let mut enqueued: HashSet<usize> = HashSet::new();
    
    // enqueue points on square perimeter ( 2 or 3 neighbors, ie < 4 neighbors)
    for i in 1..=n {
        if adj[i].len() < 4 {
            q.push_back(i);
            enqueued.insert(i);
        }
    }
    
    while q.len() > 1 {
        // strip the perimeter point
        let cut = q.pop_front().unwrap();
        // its neighbors are the new perimeter
        for neigh in &adj[cut] {
            if enqueued.insert(*neigh) {
                q.push_back(*neigh);
            }
        }
    } 
    
    Some(q[0] as u64)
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
