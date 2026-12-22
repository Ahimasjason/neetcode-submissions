impl Solution {
    pub fn num_decodings(s: String) -> i32 {
        use std::collections::HashMap;

    let by = s.into_bytes();
    let mut memo = HashMap::new();
    fn recr(idx: usize, by: &[u8], memo : &mut HashMap<usize, i32>) -> i32 {
        if idx >= by.len() {
            return 1;
        }

        if by[idx] == b'0' { return 0}
        if let Some(cost) = memo.get(&idx) {
            return *cost
        }

        let mut cost = recr(idx + 1, by, memo);
        if idx + 1 < by.len() {
            let st = str::from_utf8(&by[idx..idx+2]).unwrap().parse::<i32>().unwrap();
            if !(st > 26) {
                cost += recr(idx + 2, by, memo);
            }
        }
        memo.insert(idx, cost);
        cost
    }

    recr(0, &by, &mut memo)
    }
}
