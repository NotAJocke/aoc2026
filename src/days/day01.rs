use std::{collections::HashMap, fmt::Display};

pub fn part1(input: &str) -> impl Display {
    let map = build_occurence_map(input);

    let mut top = [(0u32, 0usize); 3];
    let mut min = 0;

    for (value, count) in map {
        if count > top[min].1 {
            top[min] = (value, count);
            min = find_min_index(&top);
        }
    }

    top.into_iter()
        .fold(1, |acc, (value, _)| acc * (value as u64))
}

pub fn part2(input: &str) -> impl Display {
    let map = build_occurence_map(input);

    let mut top = [(0u32, usize::MAX); 3];
    let mut max = 0;

    for (value, count) in map {
        if count < top[max].1 {
            top[max] = (value, count);
            max = find_max_index(&top);
        }
    }

    top.into_iter()
        .fold(1, |acc, (value, _)| acc * (value as u64))
}

fn build_occurence_map(input: &str) -> HashMap<u32, usize> {
    input.lines().fold(HashMap::new(), |mut acc, line| {
        let n = line.parse().unwrap();

        *acc.entry(n).or_default() += 1;

        acc
    })
}

fn find_min_index(arr: &[(u32, usize); 3]) -> usize {
    arr.iter()
        .enumerate()
        .min_by_key(|(_, (_, c))| *c)
        .unwrap()
        .0
}

fn find_max_index(arr: &[(u32, usize); 3]) -> usize {
    arr.iter()
        .enumerate()
        .max_by_key(|(_, (_, c))| *c)
        .unwrap()
        .0
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "186276");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "193050");
    }
}
