use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {

    heap : BinaryHeap<Reverse<i32>>,
    k : i32
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {

        let mut heap = nums.into_iter().map(Reverse).collect::<BinaryHeap<Reverse<_>>>();
        while heap.len() > k as usize {
            heap.pop();
        }
        Self {heap ,k}

    }

    pub fn add(&mut self, val: i32) -> i32 {

        self.heap.push(Reverse(val));
        if self.heap.len() > self.k as usize {self.heap.pop();}
        self.heap.peek().unwrap().0.clone()

    }
}
