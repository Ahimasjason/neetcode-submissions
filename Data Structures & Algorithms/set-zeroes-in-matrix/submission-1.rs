impl Solution {
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {

            let row = matrix.len() ;
            let col = matrix[0].len();
            let mut set = std::collections::HashSet::new();

            for r in 0..row {
                for c in 0..col {

                    if matrix[r][c] == 0 {

                        set.insert((r,c));
                    }
                }
            }

            for (zr,zc) in set {


                for r in 0..row {
                    matrix[r][zc] = 0;
                }
                for c in 0..col {
                    matrix[zr][c] = 0;
                }
            }
    }
}
