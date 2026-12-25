impl Solution {
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {

        let mut tails = vec![];


        for num in nums {

            let mut lo = 0;
            let mut hi = tails.len();
            while lo < hi {
                let mid = lo + (hi -lo ) / 2;
                if tails[mid] < num {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            if tails.len() == lo {
                tails.push(num);
            } else {
                tails[lo] = num;
            }
        }

        tails.len() as i32



    }
}
