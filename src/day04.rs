type Input = Vec<Vec<char>>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn neighbors(
    y: usize,
    x: usize,
    height: usize,
    width: usize,
) -> impl Iterator<Item = (usize, usize)> {
    let y0 = y.saturating_sub(1);
    let y1 = (y + 1).min(height - 1);
    let x0 = x.saturating_sub(1);
    let x1 = (x + 1).min(width - 1);

    (y0..=y1)
        .flat_map(move |yy| (x0..=x1).map(move |xx| (yy, xx)))
        .filter(|(yy, xx)| yy != xx)
}

fn count_at_neighbors(input: &Input, y: usize, x: usize) -> usize {
    let h = input.len();
    let w = input[0].len();

    neighbors(y, x, h, w)
        .filter(|&(ny, nx)| input[ny][nx] == '@')
        .count()
}

fn is_removable(input: &Input, y: usize, x: usize) -> bool {
    input[y][x] == '@' && count_at_neighbors(input, y, x) < 4
}

pub fn part1(input: &Input) -> u64 {
    let h = input.len();
    let w = input[0].len();

    (0..h)
        .flat_map(|y| (0..w).map(move |x| (y, x)))
        .filter(|&(y, x)| is_removable(input, y, x))
        .count() as u64
}

pub fn part2(input: &Input) -> u64 {
    let mut grid = input.clone();
    let h = grid.len();
    let w = grid[0].len();

    let idxs: Vec<_> = (0..h).flat_map(|y| (0..w).map(move |x| (y, x))).collect();
    let mut result = 0;

    loop {
        let to_remove: Vec<_> = idxs
            .iter()
            .copied()
            .filter(|&(y, x)| is_removable(&grid, y, x))
            .collect();

        if to_remove.is_empty() {
            return result;
        }

        for (y, x) in to_remove {
            grid[y][x] = '.';
            result += 1;
        }
    }
}
