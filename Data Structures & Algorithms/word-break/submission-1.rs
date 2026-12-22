impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {


    use std::collections::{HashSet, HashMap};
    let word = s.into_bytes();

    let dict = word_dict.into_iter().collect::<HashSet<_>>();

    fn recr(idx : usize, word: &Vec<u8>, dict: &HashSet<String>, memo : &mut HashMap<usize, bool>) -> bool {
        if idx >= word.len() {
            return true
        }

        if let Some(res) = memo.get(&idx) {
            return  *res;
        }
        for ptr in idx..word.len() {

            let curr_word = str::from_utf8(&word[idx..(ptr + 1)]).unwrap();
            if dict.contains(curr_word) {
                if recr(ptr + 1, word, dict, memo) {
                    memo.insert(idx, true);
                    return true
                }
            }
        }
        memo.insert(idx, false);
        return false
    }


    recr(0, &word, &dict, &mut HashMap::new())
    }
}
