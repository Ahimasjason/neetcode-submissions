impl Solution {
    pub fn merge_triplets(triplets: Vec<Vec<i32>>, target: Vec<i32>) -> bool {

        let (mut x, mut y, mut z) = (0,0,0);

        for tri in triplets {
            if tri[0] > target[0] || tri[1] > target[1] || tri[2] > target[2] {
                continue;
            } 
            x = x.max(tri[0]);
            y = y.max(tri[1]);
            z = z.max(tri[2]);
        }

        x == target[0]  &&  y == target[1] && z == target[2] 
    }
}
