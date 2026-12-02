use std::{collections::HashMap, fmt::Display};

pub fn part1(input: &str) -> impl Display {
    let waypoints: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut first = true;
    let mut pos = 0;
    let mut total = 0;

    for ch in input.trim().chars() {
        let mut steps = if first { 0 } else { 1 };

        while waypoints[(pos + steps) % waypoints.len()] != ch {
            steps += 1;
        }

        total += steps;
        pos = (pos + steps) % waypoints.len();
        first = false;
    }

    total
}

pub fn part2(input: &str) -> impl Display {
    let input = input.trim();

    let rev_waypoints: [char; 6] = ['v', 'b', 'g', 'y', 'o', 'r'];

    let waypoints_lookup =
        HashMap::from([('v', 0), ('b', 1), ('g', 2), ('y', 3), ('o', 4), ('r', 5)]);

    let instructions_len = input.len();
    let mut instructions = HashMap::<char, usize>::new();
    for ch in input.trim().chars() {
        let entry = instructions.entry(ch);
        *entry.or_default() += 1;
    }

    let mut current = 'r';
    let mut total = 0;
    let mut placed = 0;
    while placed < instructions_len {
        let idx = waypoints_lookup
            .get(&current)
            .expect("No unknown char is possible");

        for i in 0..6 {
            let instruction = rev_waypoints[(idx + i) % rev_waypoints.len()];

            if let Some(count) = instructions.get_mut(&instruction)
                && *count > 0
            {
                total += rev_waypoints.len() - i;
                current = instruction;
                placed += 1;
                *count -= 1;
                break;
            }
        }
    }

    total
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "\
obbvb";

    const EXAMPLE2: &str = "\
rybryb";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "16");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE2).to_string(), "32");
    }
}
