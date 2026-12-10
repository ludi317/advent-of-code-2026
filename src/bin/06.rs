use advent_of_code::get_nums_usize;
use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    // build adj list
    let adj = get_adj(input);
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

fn get_adj(input: &str) -> Vec<Vec<usize>> {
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
    adj
}

pub fn part_two(input: &str) -> Option<String> {
    locate(input, 2026, [(47, 30), (29, 59), (56, 35)])
}

/// Given the puzzle coordinates of lights 1, 2 and 3, find the coordinates of `target`.
fn locate(input: &str, target: usize, known: [(isize, isize); 3]) -> Option<String> {
    let adj = get_adj(input);

    // corners are the only lights with exactly 2 neighbors
    let corner_a = (0..adj.len()).find(|&i| adj[i].len() == 2)?;
    let d_a = bfs_all(corner_a, &adj);
    // the farthest corner is diagonally opposite, at distance 2 * side
    let side = (0..adj.len())
        .filter(|&i| adj[i].len() == 2)
        .map(|i| d_a[i])
        .max()? as isize
        / 2;
    // an adjacent corner is exactly one side away
    let corner_b = (0..adj.len()).find(|&i| adj[i].len() == 2 && d_a[i] == side as usize)?;
    let d_b = bfs_all(corner_b, &adj);

    // with A at (0, 0) and B at (0, side):
    //   d_a = r + c,  d_b = r + (side - c)
    let grid_pos = |id: usize| -> (isize, isize) {
        let (da, db) = (d_a[id] as isize, d_b[id] as isize);
        ((da + db - side) / 2, (da - db + side) / 2)
    };

    // try all 8 rotations/reflections of the grid against the puzzle's coordinates
    for swap in [false, true] {
        for sr in [1, -1] {
            for sc in [1, -1] {
                let orient = |(r, c): (isize, isize)| {
                    let (r, c) = if swap { (c, r) } else { (r, c) };
                    (sr * r, sc * c)
                };
                let offsets: Vec<(isize, isize)> = known
                    .iter()
                    .enumerate()
                    .map(|(i, &(x, y))| {
                        let (r, c) = orient(grid_pos(i + 1));
                        (x - r, y - c)
                    })
                    .collect();
                if offsets.iter().all(|&o| o == offsets[0]) {
                    let (dx, dy) = offsets[0];
                    let (r, c) = orient(grid_pos(target));
                    return Some(format!("{},{}", r + dx, c + dy));
                }
            }
        }
    }
    None
}

/// BFS distance from `start` to every light (usize::MAX if unreachable or unused id).
fn bfs_all(start: usize, adj: &[Vec<usize>]) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut q = VecDeque::from([start]);
    dist[start] = 0;
    while let Some(node) = q.pop_front() {
        for &neigh in &adj[node] {
            if dist[neigh] == usize::MAX {
                dist[neigh] = dist[node] + 1;
                q.push_back(neigh);
            }
        }
    }
    dist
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
        let result = locate(
            &advent_of_code::template::read_file("examples", DAY),
            7,
            [(11, 20), (10, 22), (12, 20)],
        );
        assert_eq!(result, Some("12,22".to_string()));
    }
}
