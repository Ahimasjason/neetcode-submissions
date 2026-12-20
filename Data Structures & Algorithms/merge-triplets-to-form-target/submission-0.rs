impl Solution {
    pub fn merge_triplets(triplets: Vec<Vec<i32>>, target: Vec<i32>) -> bool {

        let mut tirple = [0, 0, 0];

        for tri in triplets {

            let (x,y,z) = (tirple[0].max(tri[0]), tirple[1].max(tri[1]), tirple[2].max(tri[2]));
            if x > target[0] || y > target[1] || z > target[2] {
                continue
            }
            tirple = [x,y,z];
            
        }
        target == &tirple
    }
}
