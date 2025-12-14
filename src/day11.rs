use std::collections::HashMap;

type Adj<'a> = HashMap<&'a str, Vec<&'a str>>;
type Graph<'a> = Adj<'a>;
type Input<'a> = Graph<'a>;

pub fn parse<'a>(input: &'a str) -> Input<'a> {
    let mut adj: Adj<'a> = HashMap::new();

    for line in input.lines() {
        let (node_raw, edges_raw) = line
            .split_once(':')
            .expect("invalid input");

        let node = node_raw;
        let edges = edges_raw.split_whitespace().collect::<Vec<_>>();
        adj.entry(node).or_default().extend(edges);
    }
    adj.entry("out").or_default();
    adj
}

fn count_paths<'a>(adj: &Adj<'a>, start: &'a str, target: &'a str) -> u64 {
    fn dfs<'a>(
        adj: &Adj<'a>,
        node: &'a str,
        target: &'a str,
        memo: &mut HashMap<&'a str, u64>,
    ) -> u64 {
        if node == target {
            return 1;
        }
        if let Some(&v) = memo.get(node) {
            return v;
        }

        let mut sum = 0u64;
        if let Some(nexts) = adj.get(node) {
            for &n in nexts {
                sum += dfs(adj, n, target, memo);
            }
        }

        memo.insert(node, sum);
        sum
    }

    let mut memo = HashMap::new();
    dfs(adj, start, target, &mut memo)
}

pub fn part1(input: &Input) -> u64 {
    count_paths(input, "you", "out")
}

pub fn part2(input: &Input) -> u64 {
    count_paths(input, "svr", "fft")
        * count_paths(input, "fft", "dac")
        * count_paths(input, "dac", "out")
}