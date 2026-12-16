impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;
        use std::collections::{HashMap, HashSet};


        let mut graph = times.into_iter().fold(HashMap::<_,Vec<_>>::new(), |mut map, curr| {
            let (source, dest, cost) = (curr[0], curr[1], curr[2]);
            map.entry(source).or_default().push( (dest, cost));
            map
        } );

        let mut heap = BinaryHeap::new();
        heap.push((Reverse(0),k));

        
        let mut seen = HashSet::new();

        while let Some((curr_cost, node)) = heap.pop(){
            if seen.contains(&node) {continue};

            seen.insert(node);
            if seen.len() as i32  == n { 
                return curr_cost.0
            } 
            if let Some(neigh) = graph.get(&node) {

                for nei in neigh {
                    
                        heap.push((Reverse(nei.1 + curr_cost.0), nei.0));
                    
                }
            }
        }
        -1
    }
}
