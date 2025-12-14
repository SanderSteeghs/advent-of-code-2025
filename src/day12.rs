type Input = Vec<bool>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .skip(30)
        .map(|line| {
            let (area, pcs) = line.split_once(':').expect("invalid line");
            let (width,height) = area.split_once('x').expect("invalid area");
            let width = width.parse::<u32>().expect("invalid area");
            let height = height.parse::<u32>().expect("invalid area");

            let pcs: u32 = pcs
                .split_whitespace()
                .map(|p| p.parse::<u32>().expect("invalid num"))
                .sum();

            (width / 3) * (height / 3) >= pcs
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    input.iter().filter(|&&b| b).count() as u64
}

pub fn part2(input: &Input) -> u64 {
    0
}

// 433