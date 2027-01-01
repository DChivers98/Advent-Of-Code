use advent_of_code_2026::utils::{input, math};

fn main() {
    let input = input::read_file(1);
    let ints = input::to_ints(&input);

    println!("Day One Part 1: {}", part1(&ints));
    println!("Day One Part 2: {}", part2(&ints));
}

fn part1(ints: &[i32]) -> i32 {
    math::multiply(&math::top_x(ints, 3))
}

fn part2(ints: &[i32]) -> i32 {
    math::multiply(&math::bottom_x(ints, 3))
}
