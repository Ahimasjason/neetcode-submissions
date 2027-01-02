

use std::collections::BinaryHeap;
use std::cmp::Reverse;

struct MedianFinder {

    
    max_heap : BinaryHeap<i32>,
    min_heap : BinaryHeap<Reverse<i32>>,
    
}

impl MedianFinder {
    pub fn new() -> Self {

        Self {
            max_heap : BinaryHeap::new(),
            min_heap : BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {

        self.max_heap.push(num);
        self.min_heap.push(Reverse(self.max_heap.pop().unwrap()));
        if self.min_heap.len() > self.max_heap.len() {
            self.max_heap.push(self.min_heap.pop().unwrap().0);
        }
    }

    pub fn find_median(&self) -> f64 {

        if self.max_heap.len() == self.min_heap.len() {
            let a = *self.max_heap.peek().unwrap();
            let b = self.min_heap.peek().unwrap().0;
            return ( a as f64 + b  as f64 ) / 2.0
        }
        return (*self.max_heap.peek().unwrap()) as f64
    }
}
