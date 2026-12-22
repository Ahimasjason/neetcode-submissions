impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {

        let (mut left, mut right ) = (0, matrix.len() * matrix[0].len());

        let c = matrix[0].len();
        while left < right {

            let mid = left + (right - left) / 2;
            let row = mid / c;
            let col = mid % c;

            let n = matrix[row][col];
            if n == target { return true}
            if target > n {
                left = mid + 1;
            } else {
                right = mid;
            }

        }



        false
    }
}
