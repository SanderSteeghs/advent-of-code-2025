type Input = Vec<Vec<u64>>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|num| num.to_digit(10).expect("invalid input") as u64)
                .collect()
        })
        .collect()
}

fn max_joltage_n(bank: &[u64], digits: usize) -> u64 {
    let mut range = bank;

    let mut num = 0;
    for i in 0..digits {
        let drange = &range[..(range.len() + 1) - (digits - i)];
        let digit = drange.iter().max().expect("invalid range");
        let idx = range
            .iter()
            .position(|val| val == digit)
            .expect("empty bank");
        range = &range[idx + 1..];

        let mul = 10_u64.pow((digits - i - 1) as u32);
        num += mul * digit;
    }
    num
}

pub fn part1(input: &Input) -> u64 {
    input.iter().map(|bank| max_joltage_n(bank, 2)).sum()
}

pub fn part2(input: &Input) -> u64 {
    input.iter().map(|bank| max_joltage_n(bank, 12)).sum()
}
