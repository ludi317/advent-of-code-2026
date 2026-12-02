use advent_of_code::get_nums_usize;
use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut freqs: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let num = get_nums_usize(line)[0];
        *freqs.entry(num).or_insert(0) += 1;
    }
    let mut id1: usize = 0;
    let mut f1: usize = 0;
    let mut id2: usize = 0;
    let mut f2: usize = 0;
    let mut id3: usize = 0;
    let mut f3: usize = 0;
    for (k, v) in freqs.iter() {
        if v >= &f1 {
            id3 = id2;
            f3 = f2;

            id2 = id1;
            f2 = f1;

            id1 = *k;
            f1 = *v;
        } else if v >= &f2 {
            id3 = id2;
            f3 = f2;

            id2 = *k;
            f2 = *v;
        } else if v > &f3 {
            id3 = *k;
            f3 = *v;
        }
    }
    Some((id1 * id2 * id3) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut freqs: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let num = get_nums_usize(line)[0];
        *freqs.entry(num).or_insert(0) += 1;
    }
    let mut id1: usize = 0;
    let mut f1: usize = usize::MAX;
    let mut id2: usize = 0;
    let mut f2: usize = usize::MAX;
    let mut id3: usize = 0;
    let mut f3: usize = usize::MAX;
    for (k, v) in freqs.iter() {
        if v <= &f1 {
            id3 = id2;
            f3 = f2;

            id2 = id1;
            f2 = f1;

            id1 = *k;
            f1 = *v;
        } else if v <= &f2 {
            id3 = id2;
            f3 = f2;

            id2 = *k;
            f2 = *v;
        } else if v < &f3 {
            id3 = *k;
            f3 = *v;
        }
    }
    Some((id1 * id2 * id3) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
