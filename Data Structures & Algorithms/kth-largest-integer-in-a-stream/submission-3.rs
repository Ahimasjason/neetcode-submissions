use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {
    heap : BinaryHeap<Reverse<i32>>,
    k : usize
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {

        let mut heap = BinaryHeap::new();
        let k  = k as usize;
        for num in nums {
            
            heap.push(Reverse(num));
            if heap.len() > k {
                // pop the small
                heap.pop();
            }
        }
        Self {
            heap, k
        }
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.heap.push(Reverse(val));
        if self.heap.len() > self.k {
            self.heap.pop();
        }
        self.heap.peek().unwrap().0
    }
}
