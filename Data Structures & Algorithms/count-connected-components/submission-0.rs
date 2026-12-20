impl Solution {
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
         use std::collections::{HashMap, HashSet};

    let mut count =  0;

    let mut graph = (0..n).fold(HashMap::new(), |mut map, i| {map.insert(i, Vec::<i32>::new()); map});

    for edge in edges {
        let from = edge[0];
        let to = edge[1];
        graph.entry(from).or_default().push(to);
        graph.entry(to).or_default().push(from);
    }

    let mut visited = HashSet::new();

    for i in 0..n {

        if !visited.contains(&i){

            let node = graph.get(&i).unwrap();
            if node.len() > 0 {

                let mut stack = vec![];
                stack.push(i);
                while let Some(node) = stack.pop() {
                    visited.insert(node);

                    for &child in graph.get(&node).unwrap() {
                        if !visited.contains(&child){
                            stack.push(child);
                        }
                    }
                }
            }
            count += 1;
        }
    }


    count

    }
}
