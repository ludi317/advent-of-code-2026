advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let s: usize = input.lines().map(|line| {
        'len:
        for length in 1..=line.len() {
            let mut stamp: Vec<u8> = vec![0; length];
            for (i, b) in line.bytes().enumerate() {
                if b == b'?' {
                    continue
                }
                let idx = i % length;
                if stamp[idx] == 0 {
                    stamp[idx] = b - b'a' + 1;
                } else if stamp[idx] != b - b'a' + 1 {
                    // bad length
                    continue 'len
                }
            }
            return length
        }
        unreachable!("");
    }).sum();
    Some(s as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let s: String = input.chars().filter(|c| *c != '\n').collect();
    'len:
    for length in 1..=s.len() {
        let mut stamp: Vec<u8> = vec![0; length];
        for (i, b) in s.bytes().enumerate() {
            if b == b'?' {
                continue
            }
            let idx = i % length;
            if stamp[idx] == 0 {
                stamp[idx] = b - b'a' + 1;
            } else if stamp[idx] != b - b'a' + 1 {
                // bad length
                continue 'len
            }
        }
        return Some(length as u64)
    }
    None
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
        assert_eq!(result, Some(16));
    }
}
