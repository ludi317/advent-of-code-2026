use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut prev: isize = 0;
    let mut dist: isize = 0;
    for char in input.bytes() {
        let v = match char {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => continue,
        };
        let mut d = (v - prev + 6) % 6;
        if d == 0 {
            d = 6;
        }
        dist += d;
        prev = v;
    }
    Some(dist as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut freqs: HashMap<isize, usize> = HashMap::new();
    for char in input.bytes() {
        let v = match char {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => continue,
        };
        *freqs.entry(v).or_insert(0) += 1;
    }
    // order is r, v, b, g, y, o
    let mut prev: isize = 0; // start at r
    let mut dist = 0;
    for key in [0, 5, 4, 3, 2, 1] {
        if let Some(f) = freqs.get(&key) {
            let mut d = (key - prev + 6) % 6;
            if d == 0 {
                d = 6;
            }
            dist += d;
            dist += 6 * (f -1 ) as isize;
            prev = key;
        }
    }
    Some(dist as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(32));
    }
}
