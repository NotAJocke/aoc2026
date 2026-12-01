use std::{collections::HashMap, fmt::Display};

pub fn part1(input: &str) -> impl Display {
    let map = build_occurence_map(input.trim());

    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_by(|(_, a), (_, b)| b.cmp(a));

    v.iter().take(3).fold(1, |acc, (x, _)| acc * x)
}

pub fn part2(input: &str) -> impl Display {
    let map = build_occurence_map(input.trim());

    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_by(|(_, a), (_, b)| a.cmp(b));

    v.iter().take(3).fold(1, |acc, (x, _)| acc * x)
}

fn build_occurence_map(input: &str) -> HashMap<u32, u32> {
    input.lines().fold(HashMap::new(), |mut acc, line| {
        let n = line.parse().unwrap();

        if let Some(entry) = acc.get_mut(&n) {
            *entry += 1;
        } else {
            acc.insert(n, 1);
        }

        acc
    })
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
