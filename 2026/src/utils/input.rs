use std::fs;

pub fn read_file(day: u32) -> String {
    let path = format!("inputs/day{}.txt", day);

    fs::read_to_string(path)
        .expect("Failed to read input file")
}

pub fn to_ints(input: &str) -> Vec<i32> {
    input
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter(|s| !s.is_empty() && *s != "-")
        .map(|s| s.parse::<i32>().expect("Invalid integer"))
        .collect()
}
