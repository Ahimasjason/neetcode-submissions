impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        use std::collections::HashSet;

        let mut set = nums.into_iter().collect::<HashSet<_>>();

        let mut longest = 0;
        while !set.is_empty(){

            let n = set.iter().next().unwrap().clone();
            
            //  negative search
            let mut start = n -1;
            while set.contains(&start) {
                set.remove(&start);
                start -= 1;
            }

            let mut right  = n + 1;
            while set.contains(&right) {
                set.remove(&right);
                right += 1;
            }
            longest = longest.max(right - start - 1);
            //  forward
            set.remove(&n);
        }
        longest
    }
}
