pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    let num_lines = input.lines().count();

    let mut lines = input.lines().map(|l| l.split_whitespace());
    let it = lines.by_ref();
    let nums: Vec<_> = it
        .take(num_lines - 1)
        .map(|nums| {
            nums.map(|num| num.parse().expect("invalid num"))
                .collect::<Vec<u64>>()
        })
        .collect();
    let ops: Vec<_> = it.next().unwrap().collect();

    let mut result = 0;
    for i in 0..ops.len() {
        let op = ops[i];
        result += match op {
            "+" => (0..nums.len()).fold(0, |acc, idx| acc + nums[idx][i]),
            "*" => (0..nums.len()).fold(1, |acc, idx| acc * nums[idx][i]),
            _ => panic!("invalid op"),
        }
    }

    result
}

pub fn part2(input: &str) -> u64 {
    let lines: Vec<_> = input.lines().map(|line| line.as_bytes()).collect();
    let line_lenght = lines.iter().map(|line| line.len()).max().unwrap();

    let mut result = 0;

    let mut cols = Vec::new();
    for pos in (0..line_lenght).rev() {
        let mut chars = lines
            .iter()
            .map(|line| line.get(pos).map(|c| *c as char).unwrap_or(' '));
        let it = chars.by_ref();

        let digits: Vec<_> = it
            .take(lines.len() - 1)
            .filter(|num| *num != ' ')
            .map(|num| num as u64 - '0' as u64)
            .collect();

        let num_digits = digits.len();
        let num =  digits.iter().enumerate().fold(0, |acc, (i, digit)| {
                acc + 10u64.pow((num_digits - i - 1) as u32) * *digit
            });

        if num == 0 {
            continue;
        }

        let op = it.next().unwrap();

        cols.push(num);
        println!("{} {}", num, op);
        let add = match op {
            '+' => cols.iter().sum::<u64>(),
            '*' => cols.iter().product::<u64>(),
            ' ' => continue,
            _ => panic!("unexpected op"),
        };
        println!(" = {add}");
        result += add;

        cols.clear();
    }

    result
}
