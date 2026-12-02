macro_rules! days {
    ($($day:literal => $module:ident),* $(,)?) => {
        $( mod $module; )*

        pub fn run(day: u32, part: Option<u32>) -> Result<(), String> {
            let input = crate::read_input(day)
                .map_err(|e| format!("day {day:02}: {e}"))?;

            let show_p1 = part.is_none() || part == Some(1);
            let show_p2 = part.is_none() || part == Some(2);

            match day {
                $(
                    $day => {
                        if show_p1 {
                            timed(&format!("day {:02} part 1", $day), || $module::part1(&input));
                        }
                        if show_p2 {
                            timed(&format!("day {:02} part 2", $day), || $module::part2(&input));
                        }
                    }
                )*
                _ => return Err(format!("day {day:02} not implemented")),
            }
            Ok(())
        }
    };
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = std::time::Instant::now();
    let result = f();
    println!("{label}: {result}  ({:.2?})", start.elapsed());
}

days! {
    0 => day00,
    1 => day01,
    2 => day02,
    3 => day03,
}
