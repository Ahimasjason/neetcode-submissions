impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        use std::collections::{HashMap, BinaryHeap, VecDeque};
        use std::cmp::Reverse;

        let counter = tasks
                                                .into_iter()
                                                .fold(HashMap::new(), |mut map, curr| {*map.entry(curr).or_insert(0) += 1; map} );
        //  build the max heap we will run the max job first
        let mut max_heap: BinaryHeap<i32> = counter.values().into_iter().map(|v| *v).collect();
        let mut deque = VecDeque::new();

        let mut time = 0;
        while !deque.is_empty() || !max_heap.is_empty(){
            time += 1;
            if !max_heap.is_empty(){

                let item = max_heap.pop().unwrap();
                // i can run this task not 
                // cousmes 1 
                if item != 1{
                    //  add it to the queue
                    // it can run after `time + n`
                    deque.push_back((item -1, time + n));
                }
            } 
                // defitly t
                match deque.pop_front_if(|(_task, curr_time)| time >= *curr_time){
                    Some((task, _curr_time)) => {
                        // schedule the task
                        max_heap.push(task);
                    },
                    None => {}
                }
                //  check the if time >= curr_time then we can run this task   
            
        }
        time
    }
}
