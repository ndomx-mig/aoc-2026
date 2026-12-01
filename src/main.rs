use std::{io::Error, num::ParseIntError};

mod day01;

fn main() {
    let day = parse_day().unwrap();
    let input = read_input(day).unwrap();

    let result = match day {
        1 => day01::part1(&input),
        _ => panic!("unavailable day"),
    };

    println!("result = {}", result);
}

fn parse_day() -> Result<u8, ParseIntError> {
    let args: Vec<String> = std::env::args().collect();
    args.get(1).expect("Missing day arg").parse()
}

fn read_input(day: u8) -> Result<String, Error> {
    std::fs::read_to_string(format!("inputs/day{:02}.txt", day))
}
