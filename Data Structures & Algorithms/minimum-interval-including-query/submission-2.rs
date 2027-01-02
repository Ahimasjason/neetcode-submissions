impl Solution {
    pub fn min_interval(mut intervals: Vec<Vec<i32>>, queries: Vec<i32>) -> Vec<i32> {

        // intervals.sort_unstable();
        // let mut op = vec![];

        
        
        // for q in queries {

        //     let mut curr_min = i32::MAX;

        //     for int in &intervals {

        //         if int[0] > q {
        //             break
        //         }
        //         // println!("{} >= {} && {} <= {} {}",int[0], q, int[1], q, (int[0] >= q) & (int[1] <= q));
        //         if (int[0] <= q) & (int[1] >= q) {
        //             curr_min = curr_min.min((int[1] - int[0]) +1)
        //         }
        //     }

        //     if curr_min == i32::MAX {
        //         op.push(-1)
        //     } else { op.push(curr_min)}
        // }
        // op


        use std::collections::{BinaryHeap, BTreeSet};
        use std::cmp::Reverse;

        let mut heap = BinaryHeap::<(Reverse<_>,i32,i32)>::new();
        for int in intervals {
            let x = int[0];
            let y = int[1];
            let rng = (y - x) + 1;
            heap.push((Reverse(rng), x, y));
        }

        let mut q = BTreeSet::new();
        for i in 0..queries.len() {

            q.insert((queries[i], i));
        }


        let mut res = vec![-1; queries.len()];

        while let Some((Reverse(count), x, y)) = heap.pop() {

            let mut r = vec![];
            for rng in q.range((x,0)..=(y, usize::MAX)){
                r.push((rng.0, rng.1));
            }
            for qu in r.iter() {
                q.remove(qu);
                let idx  = qu.1 as usize;
                res[idx] = count;
            }
            
        }
        res
    }
}
