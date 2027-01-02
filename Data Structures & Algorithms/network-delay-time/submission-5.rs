impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {

        use std::collections::{HashMap, BinaryHeap, HashSet};
        use std::cmp::Reverse;
        
        let graph = times
                        .into_iter()
                        .fold(HashMap::<i32,Vec<(i32,i32)>>::new(), |mut acc, v| {

                            let fr = v[0];
                            let to = v[1];
                            let c = v[2];
                            acc.entry(fr).or_default().push((to, c));
                            acc
                        });

        let mut heap = BinaryHeap::new();
        heap.push((Reverse(0),k));
        let mut visited = HashSet::new();
        // visited.insert(k);

        while let Some((Reverse(c), node)) =  heap.pop() {
            if visited.contains(&node) {continue}
            visited.insert(node);
            if visited.len() as i32 == n  {
                return c
            }

            if !graph.contains_key(&node) { continue}
            for (neigh, cost) in &graph[&node]{
                if !visited.contains(neigh) {
                    heap.push((Reverse(*cost + c), *neigh));
                }
            }
        }

        -1



    }
}
