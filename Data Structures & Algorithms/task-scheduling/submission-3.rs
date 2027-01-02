impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        use std::collections::{VecDeque, HashMap, BinaryHeap};

        let mut counter = HashMap::<char, i32>::new();

        for c in tasks {
            *counter.entry(c).or_default() += 1;
        } 

        let mut max_heap = BinaryHeap::new();
        for val in counter.values(){
            max_heap.push(*val);
        }
        
        let mut waiting_room = VecDeque::new();

        let mut sys_time = 0;
        while !waiting_room.is_empty() || !max_heap.is_empty() {

            sys_time += 1;

            if let Some(task) = max_heap.pop(){
                if task != 1 {
                    waiting_room.push_back((task - 1, sys_time + n));    
                }
                //  or increment it and then put it in the waiting room when it will be available
                
                // continue    
            }  else {
                
                if let Some((_, ts)) = waiting_room.front() {
                    sys_time = *ts;
                }
            } 

            if let Some((task, ts)) =  waiting_room.front() {

                if sys_time >= *ts {
                    let (task, ts) = waiting_room.pop_front().unwrap();
                    max_heap.push(task);
                }
            }
        }
        sys_time
    }
}
