use std::{
    collections::{HashSet, VecDeque},
    iter::Sum,
    str::FromStr,
};

use z3::{Solver, ast::Int};

type Input = Vec<Machine>;

pub struct Machine {
    num_lights: u32,
    light_goal: u32,
    joltages_goal: Vec<u32>,
    buttons: Vec<Vec<usize>>,
}

impl FromStr for Machine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (light_goal, s) = s.split_once(']').unwrap();
        let (buttons, joltages_goal) = s.split_once('{').unwrap();

        // cleanup extra chars
        let light_goal = &light_goal[1..];
        let buttons = &buttons[1..buttons.len() - 1];
        let joltages_goal = &joltages_goal[..joltages_goal.len() - 1];

        // parse to output types
        let num_lights = light_goal.len() as u32;
        let light_goal = light_goal
            .char_indices()
            .filter(|(_, light)| *light == '#')
            .fold(0, |acc, (i, _)| acc | (1 << (num_lights - i as u32 - 1)));

        let buttons = buttons
            .split_whitespace()
            .map(|group| {
                group[1..group.len() - 1]
                    .split(',')
                    .map(|button| button.parse().expect("invalid button"))
                    .collect()
            })
            .collect();
        let joltages_goal = joltages_goal
            .split(',')
            .map(|joltage| joltage.parse().expect("invalid joltage"))
            .collect();

        Ok(Machine {
            num_lights,
            light_goal,
            buttons,
            joltages_goal,
        })
    }
}

impl Machine {
    fn button_masks(&self) -> Vec<u32> {
        self.buttons
            .iter()
            .map(|button| {
                button
                    .iter()
                    .fold(0, |mask, &i| mask ^ (1 << (self.num_lights - i as u32 - 1)))
            })
            .collect()
    }

    fn turn_on(&self) -> u64 {
        #[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
        struct BfsNode {
            state: u32,
            presses: u32,
        }

        let start = BfsNode {
            state: 0,
            presses: 0,
        };

        let masks = self.button_masks();

        let mut frontier = VecDeque::from([start]);
        let mut visited = HashSet::from([start.state]);

        while let Some(node) = frontier.pop_front() {
            if node.state == self.light_goal {
                return node.presses as u64;
            }

            for mask in &masks {
                let next_state = node.state ^ mask;

                if visited.insert(next_state) {
                    frontier.push_back(BfsNode {
                        state: next_state,
                        presses: node.presses + 1,
                    });
                }
            }
        }

        unreachable!("no feasible solution");
    }

    fn configure(&self) -> u64 {
        // decision vars: how many times each button is pressed
        let b: Vec<Int> = (0..self.buttons.len())
            .map(|i| Int::fresh_const(&format!("b_{i}")))
            .collect();
        let solver = Solver::new();

        // b_i >= 0
        for bi in &b {
            solver.assert(bi.ge(0));
        }

        // for each goal index g: sum_{buttons that touch g} b_i == goal[g]
        for (g, &target) in self.joltages_goal.iter().enumerate() {
            let touches_g = self
                .buttons
                .iter()
                .enumerate()
                .filter_map(|(i, btn)| btn.contains(&g).then_some(&b[i]));

            let sum_for_g = Int::sum(touches_g);
            solver.assert(sum_for_g.eq(target));
        }

        // minimize total presses: sum_i b_i
        let total = Int::sum(b.iter());
        solver
            .solutions([&total], false)
            .filter_map(|sol| sol[0].as_u64())
            .min()
            .expect("no solution")
    }
}

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| line.parse().expect("invalid machine"))
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    input.iter().map(|m| m.turn_on()).sum()
}

pub fn part2(input: &Input) -> u64 {
    input
        .iter()
        .map(|m| {
            println!("machine");
            m.configure()
        })
        .sum()
}
