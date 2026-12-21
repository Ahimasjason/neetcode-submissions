impl Solution {
    pub fn spiral_order(mut matrix: Vec<Vec<i32>>) -> Vec<i32> {
    use std::collections::HashSet;
    
    let mut res = Vec::with_capacity(matrix.len() * matrix.len());

    let dirs = [[0,1], [1,0], [0, -1], [-1,0]];
    let mut visisted = HashSet::new();
    let mut dir = 0;
    let mut x = 0;
    let mut y = 0;

    let r_rng = 0..(matrix.len() as i32);
    
    let rows = matrix.len();
    let cols = matrix[0].len();
    let c_rng = 0..(cols as i32);
    for _ in 0..(rows * cols) {

        res.push(matrix[x][y]);
        visisted.insert((x,y));
        let mut x1 = x as i32 +dirs[dir][0];
        let mut y1 = y as i32 + dirs[dir][1];
        if !r_rng.contains(&x1) || !c_rng.contains(&y1) || visisted.contains(&(x1 as usize, y1 as usize)) {
            dir = (dir + 1) % dirs.len();
            x1 = x as i32 +dirs[dir][0];
            y1 = y as i32 + dirs[dir][1];
        }
        x = x1 as _;
        y = y1 as _;
    }

    res
    }
}
