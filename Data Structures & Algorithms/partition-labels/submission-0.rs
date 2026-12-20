impl Solution {
    pub fn partition_labels(s: String) -> Vec<i32> {

        use std::collections::HashMap;

        let mut end_pos = HashMap::new();

        for (loc, c) in s.chars().enumerate() {
            end_pos.insert(c, loc);
        }


        let mut by = s.bytes();
        let mut res = vec![];

        let mut end = 0;
        let mut start = 0;
        for (pos, c) in s.chars().enumerate() {

            let c_end = *end_pos.get(&c).unwrap();
            end = end.max(c_end as i32);
            if end == pos as i32 {
                res.push(end - start + 1);
                start = pos as i32 + 1;
               
            }
            
        }
        res
    }
}
