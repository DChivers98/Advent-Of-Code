use advent_of_code_2026::utils::input;

fn main() {
    let input = input::read_file(2);

    println!("Day 2 Part 1: {}", part1(&input));
}

fn part1(input: &str) -> i32 {
    const TRACK: &str = "roygbv";
    let mut total = 0;
    let mut current_pos = 0;

    for ch in input.chars() {
        let next_pos = TRACK.find(ch).map(|pos| pos as i32).unwrap_or(-1);

        let mut steps = next_pos - current_pos;

        if steps <= 0 {
            steps += 6;
        }

        total += steps;
        current_pos = next_pos;
    }

    total
}
