impl Solution {
    pub fn min_increment_for_unique(mut nums: Vec<i32>) -> i32 {

        nums.sort_unstable();

        if nums.len() == 1 { return 0};

        let mut moves = 0;

        let mut prev = nums[0];

        for i in 1..nums.len() {

            let assigned = nums[i].max(prev + 1);
            moves += (assigned - (nums[i]));
            prev = assigned;
        }
        moves

    }
}
