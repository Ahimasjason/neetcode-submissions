impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {


        let prefix = {

            let mut prev = 1;
            let mut res = vec![];
            for i in 0..nums.len() {
                let curr = prev * nums[i];
                res.push(prev);
                prev = curr;
            }
            res
        };


        let mut suffix = {
            let mut prev = 1;

            let mut res = vec![];
            for i in (0..nums.len()).rev(){

                let curr = prev * nums[i];
                res.push(prev);
                prev = curr;
            }
            res.reverse();
            res
        };


        (0..nums.len()).map(|idx| prefix[idx] * suffix[idx]).collect()
    }
}
