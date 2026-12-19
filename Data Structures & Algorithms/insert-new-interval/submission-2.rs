impl Solution {
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {

        //  [1,3] , [4,6] insert = [2,5]
        //  [ 1,6]

        //  [[1,2],[3,5],[9,10]]  newInterval = [6,7]
        //  [[1,2],[3,5],[6,7],[9,10]]
        // 

        let mut i = 0;
        let mut res = vec![];
        while i < intervals.len() && intervals[i][1] < new_interval[0] {
            res.push(intervals[i].clone());
            i+= 1;
        }


        res.push(new_interval);

        // merge window
        while i < intervals.len() && intervals[i][0] <= res[res.len() -1][1]{

            let mut last= res.pop().unwrap();
            last[0]  = last[0].min(intervals[i][0]);
            last[1] = last[1].max(intervals[i][1]);
            res.push(last);
            i += 1;
        }   

        while i < intervals.len()  {

            res.push(intervals[i].clone());
            i += 1;
        }

        res

    }

    
}
