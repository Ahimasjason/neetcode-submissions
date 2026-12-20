impl Solution {
    pub fn permute(mut nums: Vec<i32>) -> Vec<Vec<i32>> {

        let mut res = vec![];


    fn directed_permutation(idx: usize, partial: &mut Vec<i32>, res: &mut Vec<Vec<i32>>){
        if idx == partial.len() {
            return res.push(partial.clone());
        }



        for i in idx..partial.len() {
            partial.swap(i, idx);
            directed_permutation(idx + 1, partial, res);
            partial.swap(i, idx);
        }
    }

    directed_permutation(0, &mut nums,  &mut res);


    res
    }
}
