use std::fmt::Display;

fn parse_line(line: &str) -> i32 {
    let number = str::parse(&line[1..]).unwrap();

    match &line[0..1] {
        "R" => number,
        "L" => -number,
        _ => unreachable!(),
    }
}

pub fn part1(input: &str) -> impl Display {
    let (_, zeroes) = input
        .lines()
        .map(parse_line)
        .fold((50, 0), |(dial, zeroes), op| {
            let new_dial = (dial + op) % 100;
            (new_dial, if new_dial == 0 { zeroes + 1 } else { zeroes })
        });

    zeroes
}

pub fn part2(input: &str) -> impl Display {
    let (_, zeroes) = input
        .lines()
        .map(parse_line)
        .fold((50, 0), |(dial, zeroes), op| {
            let new_dial = dial + op;

            let hits = if op > 0 {
                new_dial.div_euclid(100) - dial.div_euclid(100)
            } else if op < 0 {
                (dial - 1).div_euclid(100) - (new_dial - 1).div_euclid(100)
            } else {
                0
            };

            (new_dial.rem_euclid(100), zeroes + hits)
        });

    zeroes
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "3");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "6");
    }
}
