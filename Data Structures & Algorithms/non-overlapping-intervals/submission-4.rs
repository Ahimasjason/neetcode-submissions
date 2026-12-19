impl Solution {
    pub fn erase_overlap_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_unstable();

        let mut count = 0;
        let mut end = intervals[0][1];
        for i in 1..intervals.len() {

            if intervals[i][0] < end {
                count += 1;
                end = end.min(intervals[i][1]);
            } else {
                end = intervals[i][1];
            }

        }

        count
     
    }
}
