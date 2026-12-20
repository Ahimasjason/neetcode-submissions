impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {


         let mut res = vec![];


    use std::collections::{HashMap, HashSet};

    let mut graph = (0..num_courses).fold(HashMap::new(), |mut map: HashMap<i32, HashSet<_>>, i| {map.insert(i, HashSet::<i32>::new());map});
    let mut indegree = vec![0;num_courses as usize];
    for pr in prerequisites {
        let first = pr[1];
        let second = pr[0];
        indegree[second as usize] += 1;
        graph.entry(first).or_default().insert(second);
    }
    let mut stack = vec![];
    for course in 0..indegree.len() {

        if indegree[course] == 0 {
            stack.push(course);
        }
    }
    let mut visited = HashSet::new();
    while  let Some(course) = stack.pop() {
        res.push(course as i32);
        visited.insert(course);
        for &child in graph.get(&(course as i32)).unwrap(){
            if !visited.contains(&(child as usize)){
                indegree[child as usize] -= 1;
                if indegree[child as usize] == 0 {
                    stack.push(child as _);
                }
            }
        }
    }
    if res.len() == num_courses as usize{ res} else {vec![]}
    }
}
