use aoc2026;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("usage: cargo run -- <day> [1|2]");
        eprintln!("       cargo run -- all");
        return ExitCode::FAILURE;
    }

    // if args[0] == "all" {
    //     for day in 1..=25 {
    //         if let Err(e) = aoc2026::days::run(day, None) {
    //             if !e.contains("not implemented") {
    //                 eprintln!("{e}");
    //                 return ExitCode::FAILURE;
    //             }
    //         }
    //     }
    //     return ExitCode::SUCCESS;
    // }

    let day = match args[0].parse::<u32>() {
        Ok(d) => d,
        Err(_) => {
            eprintln!("invalid day: {}", args[0]);
            return ExitCode::FAILURE;
        }
    };
    let part = args.get(1).and_then(|s| s.parse().ok());

    match aoc2026::days::run(day, part) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
