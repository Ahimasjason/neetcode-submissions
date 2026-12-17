impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {

        let nr = matrix.len();
        let nc = matrix[0].len();
        let mut hi = ((nr * nc) - 1) as i32;
        let mut lo = 0;

        while lo <= hi {
            let mid = lo + (hi - lo) /2;

            let row = mid / nc as i32;
            let col = mid % nc as i32;
            let val = matrix[row as usize][col as usize];
            if val == target { return true}

            if target < val {
                hi = mid -1;
            } else {lo = mid + 1}
        }
        false
    }

}
