impl Solution {
    pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32 {

        use std::collections::{HashMap, HashSet};
    use std::collections::VecDeque;

    let mut graph = HashMap::<String, Vec<String>>::new();
    for word in word_list {
        let mut by = word.chars().collect::<Vec<_>>();

        for i in 0..by.len() {
            let c = by[i];
            by[i] = '*';
            graph.entry(by.iter().cloned().collect()).or_default().push(word.clone());
            by[i] = c;
        }
    }

    let mut q = VecDeque::new();
    q.push_back((begin_word, 1));
    let mut visited = HashSet::new();
    while let Some((word,count)) = q.pop_front() {
        if word == end_word { return count}
        visited.insert(word.clone());

        let mut by = word.chars().collect::<Vec<_>>();

        for i in 0..by.len() {

            let c = by[i];
            by[i] = '*';

            if let Some(strings) = graph.get(&(by.iter().cloned().collect::<String>())){

                    for str in strings {
                        if !visited.contains(str) {
                            q.push_back((str.clone(), count + 1));
                        }
                    }
            }
            by[i] = c;
        }

        
    }

    0
    }
}
