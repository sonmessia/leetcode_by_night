use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut in_degree: HashMap<i32, i32> = HashMap::new();
        let mut out_degree: HashMap<i32, i32> = HashMap::new();

        for pair in &pairs {
            let (start, end) = (pair[0], pair[1]);
            graph.entry(start).or_default().push(end);
            *out_degree.entry(start).or_insert(0) += 1;
            *in_degree.entry(end).or_insert(0) += 1;
        }

        let mut start_node = pairs[0][0];
        for (&node, &out_deg) in &out_degree {
            let in_deg = *in_degree.get(&node).unwrap_or(&0);
            if out_deg > in_deg {
                start_node = node;
                break;
            }
        }

        let mut stack = vec![start_node];
        let mut result = Vec::with_capacity(pairs.len() + 1);

        while let Some(&curr) = stack.last() {
            if let Some(neighbors) = graph.get_mut(&curr) {
                if let Some(next_node) = neighbors.pop() {
                    stack.push(next_node);
                    continue;
                }
            }
            result.push(stack.pop().unwrap());
        }

        result.reverse();
        result.windows(2).map(|w| vec![w[0], w[1]]).collect()
    }
}
