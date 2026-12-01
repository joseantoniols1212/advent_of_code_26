use std::fs;

pub fn read_input(day: u8) -> String {
    let path = format!("input/day{}.txt", day);
    fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("Failed to read input file: {}", path))
}