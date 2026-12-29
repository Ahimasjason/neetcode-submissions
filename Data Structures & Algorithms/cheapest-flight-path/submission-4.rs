impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        // use std::collections::{HashMap, HashSet, BinaryHeap};
        // use std::cmp::Reverse;
        // let mut graph = HashMap::<i32, Vec<(i32, i32)>>::new();
        // for flight in flights {
        //     let src = flight[0];
        //     let dst = flight[1];
        //     let cost = flight[2];

        //     graph.entry(src).or_default().push((dst, cost));
        // }

        // let mut heap = BinaryHeap::new();
        // heap.push((Reverse(0), src, -1));
        // // let mut visited = HashSet::new();
        // // println!("{:?}", graph);
        // while let Some((Reverse(cost), reach, stop)) = heap.pop() {
        //     // println!("{:?}", &heap);
        //     if reach == dst { return cost }
        //     // visited.insert(reach);
        //     if let Some(neigh) = graph.get(&reach) {

        //         for tickets in neigh {

        //             let to = tickets.0;
        //             let ct = tickets.1;
        //             if  !(stop + 1 > k){
        //                 heap.push((Reverse(ct+cost), to, stop + 1));
        //             } 
        //         }
        //     }

        // }
        // -1

        let mut TABLE : Vec<_> = vec![i32::MAX; n as usize];
        // [ 0, -1, -1, -1]
        //   0   1   2   3
        TABLE[src as usize] = 0;

        //  go through all until stops
        for _ in 0..=k {
            let mut temp = TABLE.clone();
            for flight in &flights {

                let fr = flight[0];
                let to = flight[1];
                let cost = flight[2];
                // we have not yet reached from 
                if TABLE[fr as usize] == i32::MAX {
                    continue
                }
                if temp[to as usize] == i32::MAX ||  (TABLE[fr as usize] + cost) < temp[to as usize] {
                    temp[to as usize] = cost + TABLE[fr as usize];
                }
            }

            TABLE = temp;
        }
        if TABLE[dst as usize] != i32::MAX {
            TABLE[dst as usize]
        } else { 
            -1
        }
    }
}
