impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {

        use std::collections::{BinaryHeap, HashMap, HashSet};
    use std::cmp::Reverse;

    let mut graph = (0..=n).fold(HashMap::new(), |mut map, i| {map.insert(i, Vec::<(i32, i32)>::new()); map});
    for time in times {

        let fr = time[0];
        let to = time[1];
        let cost = time[2];
        graph.entry(fr).or_default().push((to, cost));
    }

    let mut visisted = HashSet::new();
    let mut heap = BinaryHeap::new();
    heap.push((Reverse(0), k));
    

    while let Some((Reverse(cost), node)) = heap.pop() {
        if visisted.contains(&node){ continue;}
        visisted.insert(node);
        if visisted.len() == n as usize {return cost}

        for (neigh, n_cost) in graph.get(&node).unwrap() {
            
            
                heap.push( (Reverse(n_cost + cost), *neigh));
            
            // heap.push((Reverse(neigh.1),))
        }
    }

    
    -1
    }
}
