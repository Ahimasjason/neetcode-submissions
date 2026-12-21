impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
                use std::collections::HashSet;
    let mut set = nums.iter().cloned().collect::<HashSet<_>>();

    let mut max_count  = 0;
    while !set.is_empty() {

        let item = *set.iter().next().unwrap();
        set.remove(&item);

        let mut left = item -1;
        while set.contains(&left) {
            set.remove(&left);
            left -= 1;

        }

        let mut right = item + 1;
        while  set.contains(&right){
            set.remove(&right);
            right += 1;
        }

        max_count = max_count.max(right - left -1);
    }

    max_count


    }
}
