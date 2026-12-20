impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
          let mut res = vec![];

        fn recr(
            n : usize, 
            idx: usize, 
            partial : &mut Vec<char>, 
            res : &mut Vec<String>,
            oc : usize,
            cc : usize
        ){
            if oc == n && cc == n {return res.push(partial.iter().cloned().collect()) ;}
            
            if oc < n {
                partial.push('(');
                recr(n, idx + 1, partial, res, oc + 1, cc);
                partial.pop();
            }
            if cc < oc {
                partial.push(')');

                recr(n, idx + 1, partial, res, oc, cc + 1);
                partial.pop();
            }

        }

        recr(n as _ , 0, &mut Vec::new(), &mut res, 0, 0);
        res
    }
}
