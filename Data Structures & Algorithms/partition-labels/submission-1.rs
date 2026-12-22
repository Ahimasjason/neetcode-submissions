impl Solution {
    pub fn partition_labels(s: String) -> Vec<i32> {

        use std::collections::HashMap;
        let mut map = HashMap::new();
        let by = s.into_bytes();
        for i in 0..by.len() {
            map.insert(by[i] , i);
        }


        let mut curr_max = 0;
        let mut start_point = 0;

        let mut res = vec![];

        for i in 0..by.len() {

            let c = by[i];
            let idx = map[&c];
            curr_max = curr_max.max(idx);
            if curr_max == i {
                res.push((i - start_point + 1 ) as i32);
                curr_max = 0;
                start_point = i + 1;
            }
        }

        res


    }
}
