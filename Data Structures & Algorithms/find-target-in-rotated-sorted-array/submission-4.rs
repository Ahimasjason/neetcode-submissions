impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {

        let (mut lo, mut hi) = (0, nums.len() -1);
        while lo < hi {

            let mid = lo + (hi - lo) /2;
            if nums[mid] == target { return mid as _}
            if nums[mid] < nums[hi] {
                //  right is sorted

                if nums[mid] < target && target <= nums[hi] {
                    lo = mid + 1;
                } else {
                    hi = mid ;
                }
                
            } else {
                //  left is sorted
                if nums[lo] <= target  && target < nums[mid] {
                    hi = mid ;
                } else {
                    lo = mid + 1 ;
                }
            }
        }
        if nums[lo] == target { lo  as i32} else { -1}
    }
}
