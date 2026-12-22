impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {

        let (mut left, mut right) = (0, nums.len() );

        while left < right {

            let mid =left +  (right - left) / 2;
            if nums[mid as usize] == target {
                return mid as i32
            }

            if target > nums[mid as usize] {
                
                left = mid + 1
            } else {
                right = mid ;
            }
        }

        -1
    }
}
