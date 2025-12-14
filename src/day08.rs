use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    str::FromStr,
};

type Input = (u64, u64);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Point3d {
    x: i64,
    y: i64,
    z: i64,
}

impl Point3d {
    fn dist(&self, other: &Point3d) -> f64 {
        f64::sqrt(
            (i64::pow(self.x - other.x, 2)
                + i64::pow(self.y - other.y, 2)
                + i64::pow(self.z - other.z, 2)) as f64,
        )
    }
}

impl FromStr for Point3d {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nums = s.split(',');
        let nums = nums.by_ref();
        Ok(Point3d {
            x: nums.next().unwrap().parse().unwrap(),
            y: nums.next().unwrap().parse().unwrap(),
            z: nums.next().unwrap().parse().unwrap(),
        })
    }
}

impl Display for Point3d {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{},{}", self.x, self.y, self.z)
    }
}

pub fn parse(input: &str) -> Input {
    parse_testable(input, 1000)
}

pub fn parse_testable(input: &str, limit: usize) -> Input {
    let input: Vec<_> = input
        .lines()
        .flat_map(|line| line.parse::<Point3d>())
        .collect();

    // compute pairwise distances
    let mut dists: Vec<((usize, usize), f64)> = Vec::new();
    for i in 0..input.len() {
        let from = &input[i];
        for (j, to) in input.iter().enumerate().skip(i + 1) {
            let dist = from.dist(to);
            dists.push(((i, j), dist));
        }
    }

    // sorted by distace
    dists.sort_unstable_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    let mut conn_made = 0; // number of junciton boxes connected
    let mut non_empty = 0;
    let mut circuits: Vec<HashSet<usize>> = Vec::new();
    let mut junc_to_circuit: HashMap<usize, usize> = HashMap::new();

    let (mut part1, mut part2) = (0, 0);

    for ((i, j), _dist) in dists.into_iter() {
        match (
            junc_to_circuit.get(&i).copied(),
            junc_to_circuit.get(&j).copied(),
        ) {
            (None, None) => {
                junc_to_circuit.insert(i, circuits.len());
                junc_to_circuit.insert(j, circuits.len());
                let new_circuit = HashSet::from([i, j]);
                circuits.push(new_circuit);
                non_empty += 1;
            }
            (Some(a), None) => {
                junc_to_circuit.insert(j, a);
                circuits[a].insert(j);
            }
            (None, Some(b)) => {
                junc_to_circuit.insert(i, b);
                circuits[b].insert(i);
            }
            (Some(a), Some(b)) if a == b => {
                // do nothing
            }
            (Some(a), Some(b)) => {
                // move all b's to a
                let circuit_b = circuits.remove(b);
                circuits.insert(b, HashSet::new());
                for junc in &circuit_b {
                    junc_to_circuit.insert(*junc, a);
                }
                circuits[a].extend(circuit_b);
                non_empty -= 1;
            }
        }

        if part2 == 0 && non_empty == 1 && junc_to_circuit.len() == input.len() {
            part2 = (input[i].x * input[j].x) as u64;
        }

        conn_made += 1;
        if part1 == 0 && conn_made == limit {
            let mut by_count: Vec<_> = circuits.iter().map(|c| c.len()).collect();
            by_count.sort_unstable();
            by_count.reverse();
            part1 = by_count.iter().take(3).product::<usize>() as u64
        }

        if part1 > 0 && part2 > 0 {
            return (part1, part2);
        }
    }

    unreachable!();
}

pub fn part1(input: &Input) -> u64 {
    input.0
}

pub fn part2(input: &Input) -> u64 {
    input.1
}
