impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {


    let mut parent = vec![-1; edges.len() + 1];
    
    fn find(idx : i32, parent: &Vec<i32>) -> i32 {

        let mut idx = idx;
        while parent[idx as usize] != -1 {
            idx = parent[idx as usize]
        }
        idx
    }


    // fn union(n1: i32, n2: i32, parent: &mut Vec<i32>) {
        
    //     let p1 = find(n1, parent);
    //     let p2 = find(n2, parent);
    //     if p1 != p2 {
    //         parent[p2 as usize] = p1
    //     }
    // }

    let mut stack = vec![];
    for edge in edges {
        let first = edge[0];
        let second  = edge[1];
        let fp = find(first, &parent);
        let sp = find(second, &parent);
        if fp != sp {
            parent[sp as usize] = fp
        } else {
            stack.push(vec![first, second]);
        }
    }
    stack.pop().unwrap_or_default()
    }
}
