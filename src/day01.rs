type Input = Vec<i32>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let (d, num) = line.split_at(1);
            let num = num.parse::<i32>().expect("invalid num");
            match d {
                "R" => num,
                "L" => -num,
                _ => panic!(),
            }
        })
        .collect()
}

struct Clock {
    value: i32,
    start: i32,
    end: i32,
}

impl Clock {
    fn new(start: i32, end: i32, value: i32) -> Self {
        Clock { start, end, value }
    }

    fn len(&self) -> u32 {
        (self.end - self.start + 1) as u32
    }

    fn add(&mut self, num: i32) -> bool {
        let num = num % self.len() as i32;

        let target = self.value + num;
        if target > self.end {
            let overshoot = (target - self.end - 1).abs();
            self.value = self.start + overshoot;
            true
        } else if target < self.start {
            let overshoot = (target - self.start + 1).abs();
            self.value = self.end - overshoot;
            true
        } else {
            self.value = target;
            false
        }
    }
}

pub fn part1(input: &Input) -> u32 {
    let mut clock = Clock::new(0, 99, 50);
    let mut result = 0;

    for delta in input {
        clock.add(*delta);
        if clock.value == 0 {
            result += 1;
        }
    }

    result
}

pub fn part2(input: &Input) -> u32 {
    let mut clock = Clock::new(0, 99, 50);
    let mut result = 0;

    for delta in input {
        result += delta.unsigned_abs() / clock.len();

        let prev_value = clock.value;
        let overflow = clock.add(*delta);
        if clock.value == 0 || prev_value != 0 && overflow {
            result += 1;
        }
    }

    result
}
