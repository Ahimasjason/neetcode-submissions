impl Solution {
    pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
       
        intervals.sort_unstable();
        let mut res = vec![];
        res.push(intervals[0].clone());
       for i in 1..intervals.len() {
            //  [1,3] , [1,5] 
            if res[res.len() -1 ][1] >= intervals[i][0] {
                let last = res.last_mut().unwrap();
                last[0] = last[0].min(intervals[i][0]);
                last[1] = last[1].max(intervals[i][1]);
            } else {
                res.push(intervals[i].clone())
            }

       }

       res
    }
}
