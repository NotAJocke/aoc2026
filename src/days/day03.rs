use std::{collections::HashSet, fmt::Display};

pub fn part1(input: &str) -> impl Display {
    let input = input.trim();

    let coordinates = trees_coordinates(input);
    let mut square_count = 0;

    for &c1 in coordinates.iter() {
        for &c2 in coordinates.iter() {
            if c1 == c2 {
                continue;
            }

            let col_dist = c2.0 - c1.0;
            let row_dist = c2.1 - c1.1;

            if row_dist <= 0 || col_dist <= 0 {
                continue;
            }

            if row_dist != col_dist {
                continue;
            }

            let corner1 = (c2.0, c1.1);
            let corner2 = (c1.0, c2.1);

            if coordinates.contains(&corner1) && coordinates.contains(&corner2) {
                square_count += 1;
            }
        }
    }

    square_count
}

pub fn part2(input: &str) -> impl Display {
    let input = input.trim();

    let coordinates = trees_coordinates(input);
    let mut square_count = 0;

    for &c1 in coordinates.iter() {
        for &c2 in coordinates.iter() {
            if c1 == c2 {
                continue;
            }

            let col_dist = c2.0 - c1.0;
            let row_dist = c2.1 - c1.1;

            if row_dist.rem_euclid(2) != col_dist.rem_euclid(2) {
                continue;
            }

            let corner1 = ((c1.0 + c2.0 + row_dist) / 2, (c1.1 + c2.1 - col_dist) / 2);
            let corner2 = ((c1.0 + c2.0 - row_dist) / 2, (c1.1 + c2.1 + col_dist) / 2);

            if coordinates.contains(&corner1) && coordinates.contains(&corner2) {
                square_count += 1;
            }
        }
    }

    square_count / 4
}

fn trees_coordinates(input: &str) -> HashSet<(isize, isize)> {
    let mut coordinates = HashSet::new();

    let mut i = 0;
    let mut j = 0;

    for c in input.chars() {
        match c {
            '\n' => {
                i = 0;
                j += 1;
            }
            '.' => i += 1,
            '#' => {
                coordinates.insert((i, j));
                i += 1;
            }
            _ => unreachable!(),
        }
    }

    coordinates
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLES_1_SQUARE: [&str; 4] = [
        "\
#...#
.....
.....
.....
#...#",
        "\
.#..#
.....
.....
.#..#
.....",
        "\
.....
.....
.##..
.##..
.....",
        "\
#.###
.##.#
##.##
.#.#.
.##.#",
    ];

    const EXAMPLE2: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE3: &str = "\
#####
#####
#####
#####
#####";

    #[test]
    fn examples_1_square_part1() {
        for (i, ex) in EXAMPLES_1_SQUARE.into_iter().enumerate() {
            assert_eq!(part1(ex).to_string(), "1", "In {i}");
        }
    }

    #[test]
    fn example2_part1() {
        assert_eq!(part1(EXAMPLE2).to_string(), "5");
    }

    #[test]
    fn example3_part1() {
        assert_eq!(part1(EXAMPLE3).to_string(), "30");
    }

    const EXAMPLES_1_SQUARE_P2: [&str; 4] = [
        "\
#...#
.....
.....
.....
#...#",
        "\
.#...
....#
.....
#....
...#.",
        "\
..#..
.....
#...#
.....
..#..",
        "\
....#..
.......
#......
.......
......#
.......
..#....",
    ];

    const EXAMPLE2_P2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE3_P2: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn example_part2() {
        for (i, ex) in EXAMPLES_1_SQUARE_P2.into_iter().enumerate() {
            assert_eq!(part2(ex).to_string(), "1", "In {i}");
        }
    }

    #[test]
    fn example2_p2() {
        assert_eq!(part2(EXAMPLE2_P2).to_string(), "6");
    }

    #[test]
    fn example3_p2() {
        assert_eq!(part2(EXAMPLE3_P2).to_string(), "196");
    }
}
