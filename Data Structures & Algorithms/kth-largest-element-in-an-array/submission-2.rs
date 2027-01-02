impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {

        use std::collections::BinaryHeap;
        use std::cmp::Reverse;

        let mut heap = nums.into_iter().collect::<BinaryHeap<_>>();

        let mut i = 0;
        while let Some(num) = heap.pop() {
            i += 1;
            if i == k {
                return num
            }
        }
        -1 

    }
}
