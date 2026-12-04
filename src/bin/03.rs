advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let sparse: Vec<Vec<usize>> = input
        .lines()
        .map(|line| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| *b == b'#')
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    let mut count = 0;
    for top_row in 0..sparse.len() {
        for top_left in 0..sparse[top_row].len() {
            for top_right in top_left + 1..sparse[top_row].len() {
                let d = (sparse[top_row][top_right] - sparse[top_row][top_left]) as usize;
                let left_col = sparse[top_row][top_left];
                let right_col = sparse[top_row][top_right];
                if top_row + d < sparse.len() {
                    let bot_cols: &Vec<usize> = &sparse[top_row + d];
                    if bot_cols.binary_search(&left_col).is_ok()
                        && bot_cols.binary_search(&right_col).is_ok()
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Some(count as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let sparse: Vec<Vec<usize>> = input
        .lines()
        .map(|line| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| *b == b'#')
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    let mut count = 0;
    // p1 is the top point of the rhombus
    for p1_r in 0..sparse.len() {
        for p1_c in &sparse[p1_r] {
            for p2_r in p1_r + 1..sparse.len() {
                let p2_cols: &Vec<usize> = &sparse[p2_r];
                let hi = p2_cols.partition_point(|x| x <= p1_c);
                for idx in 0..hi {
                    // pick p2 s.t. it is to the left (inclusive) and beneath (exclusive) p1
                    let p2_c = p2_cols[idx];
                    let l = (p1_c - p2_c) as usize;
                    let d = l + p2_r - p1_r;
                    // now that d and l are known, see if p3 and p4 exist
                    let p3_r = p1_r + d;
                    if p3_r >= sparse.len() {
                        continue
                    }
                    let p3_cols: &Vec<usize> = &sparse[p3_r];
                    if p3_cols.binary_search(&(p1_c + d  - 2 * l )).is_err() {
                        continue
                    }
                    let p4_r = p1_r + l;
                    if p4_r >= sparse.len() {
                        continue
                    }
                    let p4_cols: &Vec<usize> = &sparse[p4_r];
                    if p4_cols.binary_search(&(p1_c + d - l )).is_ok() {
                        count += 1;
                    }
                    
                }
            }
        }
    }
    Some(count as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
