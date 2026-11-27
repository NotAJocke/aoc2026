pub mod days;

pub fn read_input(day: u32) -> std::io::Result<String> {
    std::fs::read_to_string(format!("inputs/day{:02}.txt", day))
}
