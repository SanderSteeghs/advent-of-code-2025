use std::collections::HashMap;

type NodeId = (usize, usize);

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Copy, Debug)]
pub struct Node {
    id: NodeId,
    left: Option<NodeId>,
    right: Option<NodeId>,
}

impl Node {
    fn new(y: usize, x: usize) -> Self {
        Self {
            id: (y, x),
            left: None,
            right: None,
        }
    }

    fn set_left(&mut self, id: NodeId) {
        self.left = Some(id);
    }

    fn set_right(&mut self, id: NodeId) {
        self.right = Some(id);
    }

    fn is_splitter(&self) -> bool {
        self.left.is_some() && self.right.is_some()
    }
}

type Input = HashMap<NodeId, Node>;

pub fn parse(input: &str) -> Input {
    let input: Vec<_> = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect();

    let mut nodes: HashMap<NodeId, Node> = HashMap::new();

    let start = input[0].iter().position(|c| *c == 'S').unwrap();
    let s_node = Node::new(0, start);

    nodes.insert(s_node.id, s_node);
    let mut beam_heads = vec![s_node.id];

    for (y, row) in input.iter().enumerate().skip(1) {
        let mut new_heads = Vec::new();

        for &(y2, x) in &beam_heads {
            let node = nodes.get_mut(&(y2, x)).unwrap();
            let ch = row[x];

            if ch == '^' {
                let left = Node::new(y, x - 1);
                let right = Node::new(y, x + 1);
                node.set_left(left.id);
                node.set_right(right.id);

                nodes.insert(left.id, left);
                nodes.insert(right.id, right);
                new_heads.extend([left.id, right.id]);
            } else {
                let next = Node::new(y, x);
                node.set_left(next.id);
                nodes.insert(next.id, next);
                new_heads.push(next.id);
            }
        }

        new_heads.sort_unstable();
        new_heads.dedup();
        beam_heads = new_heads;
    }

    nodes
}

pub fn part1(input: &Input) -> u64 {
    input.values().filter(|n| n.is_splitter()).count() as u64
}

pub fn part2(nodes: &Input) -> u64 {
    fn get_num_timelines(
        nodes: &HashMap<NodeId, Node>,
        node: NodeId,
        memo: &mut HashMap<NodeId, u64>,
    ) -> u64 {
        if let Some(result) = memo.get(&node) {
            return *result;
        }

        let node = match nodes.get(&node) {
            Some(node) => node,
            None => return 1,
        };

        let left = node
            .left
            .map(|l| get_num_timelines(nodes, l, memo))
            .unwrap_or(1);

        let right = node
            .right
            .map(|r| get_num_timelines(nodes, r, memo))
            .unwrap_or(0);

        memo.insert(node.id, left + right);
        left + right
    }

    let s_node = nodes.iter().find(|n| n.0.0 == 0).unwrap().0;
    let mut memoization = HashMap::new();
    get_num_timelines(nodes, *s_node, &mut memoization)
}
