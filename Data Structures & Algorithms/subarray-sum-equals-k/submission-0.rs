impl Solution {
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        use std::collections::HashMap;

        let mut map = HashMap::new();

        let mut res = 0;
        map.insert(0,1);
        let mut sum = 0 ;

        for num in nums {
            sum += num;
            if let Some(item) = map.get(&(sum - k)) {
                res += *item;
            }
            *map.entry(sum).or_default() += 1;
        }
        res
    }
}
