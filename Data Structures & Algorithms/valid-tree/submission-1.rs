impl Solution {
    pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
         use std::collections::HashMap;
    use std::collections::HashSet;

    let mut graph = (0..n).fold(HashMap::new(), |mut map, n|  {map.insert(n, Vec::<i32>::new()); map});

    for edge in edges {
        let from = edge[0];
        let to = edge[1];
        graph.entry(from).or_default().push(to);
        graph.entry(to).or_default().push(from);
    }

    let mut stack = vec![(0, -1)];
    let mut visited = HashSet::new();
    while let Some((node, parent)) = stack.pop() {
        visited.insert(node);

        for &child in graph.get(&node).unwrap() {
            if child == parent {continue}
            if visited.contains(&child) {return false}
            stack.push((child, node));
        }

    }


    visited.len() as i32 == n
    }
}
