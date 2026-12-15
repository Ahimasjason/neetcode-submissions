impl Solution {
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {

        let mut rv = Vec::with_capacity(intervals.len());
        let mut idx  = 0;
        while idx < intervals.len() &&  intervals[idx][1] < new_interval[0] {
            rv.push(intervals[idx].clone());
            idx += 1;
        }

        rv.push(new_interval);
        // second pass 

        //  1---2---3---4---5---6---7
        //      ------------
        //  ---------
        //  while the current_idx start is less than end of last 
        while idx < intervals.len() && intervals[idx][0] <= rv[rv.len() -1][1]{

            let prev = rv.len() -1;
            rv[prev][0] = rv[prev][0].min(intervals[idx][0]);
            rv[prev][1] = rv[prev][1].max(intervals[idx][1]);
            idx +=1;
        }

        for i in idx..intervals.len() {
            rv.push(intervals[i].clone());
        }
        rv
    }

    
}
