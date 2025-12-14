use std::ops::Range;

pub struct Input {
    ranges: Vec<Range<u64>>,
    values: Vec<u64>,
}

pub fn parse(input: &str) -> Input {
    let mut lines = input.lines();
    let it = lines.by_ref();
    let ranges = it
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let (start, end) = line.split_once('-').expect("no range");
            let (start, end) = (
                start.parse().expect("invalid range start"),
                end.parse::<u64>().expect("invalid range end"),
            );
            start..(end + 1)
        })
        .collect();
    let values = it.map(|line| line.parse().expect("invalid num")).collect();

    Input { ranges, values }
}

pub fn part1(input: &Input) -> u64 {
    let mut result = 0;
    'outer: for num in input.values.iter() {
        for range in input.ranges.iter() {
            if range.contains(num) {
                result += 1;
                continue 'outer;
            }
        }
    }

    result
}

pub fn part2(input: &Input) -> u64 {
    let mut ranges = input.ranges.clone();
    ranges.sort_by_cached_key(|x| x.start);
    let end = ranges
        .iter()
        .max_by_key(|r| r.end)
        .expect("empty ranges list");

    let mut result = end.end - ranges[0].start;

    let mut head_idx = 0;
    let mut next_idx = 0;

    let mut curr = ranges[0].clone();
    while head_idx < ranges.len() && next_idx + 1 < ranges.len() {
        let next = &ranges[next_idx + 1];

        // gap detected
        if curr.end < next.start {
            head_idx = next_idx + 1;
            next_idx = head_idx;
            result -= next.start - curr.end;

            curr.end = ranges[head_idx].end;
        } else {
            next_idx += 1;
            curr.end = curr.end.max(next.end);
        }
    }

    result
}
