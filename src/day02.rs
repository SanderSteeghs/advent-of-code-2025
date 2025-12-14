type Input = Vec<(u64, u64)>;

pub fn parse(input: &str) -> Input {
    input
        .split(',')
        .map(|range| {
            let (start, end) = range.split_once('-').expect("invalid range");
            (start.parse().unwrap(), end.parse().unwrap())
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    fn is_valid(num: u64) -> bool {
        let num = num.to_string();
        if !num.len().is_multiple_of(2) {
            return false;
        }

        let mid = num.len() / 2;
        let (head, tail) = num.split_at(mid);
        tail.contains(head)
    }

    input
        .iter()
        .flat_map(|(s, e)| (*s..=*e).map(|num: u64| num))
        .filter(|num| is_valid(*num))
        .sum::<u64>()
}

pub fn part2(input: &Input) -> u64 {
    fn is_valid(num: u64) -> bool {
        let num = num.to_string();
        for i in 1..=num.len() / 2 {
            let (head, tail) = num.split_at(i);
            let repeat = head.repeat(tail.len() / head.len());
            if repeat == tail {
                return true;
            }
        }

        false
    }

    input
        .iter()
        .flat_map(|(s, e)| (*s..=*e).map(|num: u64| num))
        .filter(|num| is_valid(*num))
        .sum::<u64>()
}
