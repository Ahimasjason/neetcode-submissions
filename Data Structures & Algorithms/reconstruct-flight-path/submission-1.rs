use std::collections::HashMap;

impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {

        // [["BUF","HOU"],["HOU","SEA"],["JFK","BUF"]]
    use std::collections::{HashMap, HashSet, VecDeque};
  let mut tickets = tickets;
    tickets.sort();
    tickets.reverse();
    let mut graph = tickets
                                            .into_iter()
                                            .fold(HashMap::<String, Vec<String>>::new(), |mut map,mut tic| {
                                                let to = tic.pop().unwrap();
                                                let from = tic.pop().unwrap();
                                                map.entry(from).or_default().push(to);
                                                map
                                            });

    let mut res = vec![];
    let mut stack = vec!["JFK".to_string()];

    while !stack.is_empty(){
        let last = stack.last().unwrap();
        if !graph.contains_key(last){
            let last = stack.pop().unwrap();
            res.push(last);
            continue;
        }
        if let Some(tickets) = graph.get_mut(last) {
            if let Some(next) = tickets.pop() {
                stack.push(next);
            } else {
                let last = stack.pop().unwrap();
                res.push(last);
            }  
        } 
    }
    res.reverse();
    res

    }
}
