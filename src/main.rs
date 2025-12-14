use std::env::args;
use std::fs::read_to_string;
use std::time::Instant;

type DayFn = fn(&str) -> (String, String);

macro_rules! day_runner {
    ($mod:ident) => {{
        use advent_of_code_2025::$mod::*;

        fn run(data: &str) -> (String, String) {
            let input = parse(data);
            let part1 = part1(&input).to_string();
            let part2 = part2(&input).to_string();
            (part1, part2)
        }

        run
    }};
}

fn get_day_runner(day: u32) -> DayFn {
    match day {
        1 => day_runner!(day01),
        2 => day_runner!(day02),
        3 => day_runner!(day03),
        4 => day_runner!(day04),
        5 => day_runner!(day05),
        6 => day_runner!(day06),
        7 => day_runner!(day07),
        8 => day_runner!(day08),
        9 => day_runner!(day09),
        10 => day_runner!(day10),
        11 => day_runner!(day11),
        12 => day_runner!(day12),
        // ...
        _ => panic!("Day {} not implemented", day),
    }
}

fn main() {
    let mut iter = args().flat_map(|it| it.parse::<u32>());
    let day = iter.next().expect("usage: advent-of-code-2025 <day>");

    let path = format!("input/day{day:02}.txt");

    if let Ok(data) = read_to_string(&path) {
        let instant = Instant::now();
        let runner = get_day_runner(day);
        let (part1, part2) = runner(&data);
        let elapsed = instant.elapsed();

        println!("Part 1: {part1}");
        println!("Part 2: {part2}");
        println!("Elapsed: {:?}", elapsed);
    } else {
        eprintln!("Missing input!");
    }
}
