impl Solution {
    pub fn is_n_straight_hand(mut hand: Vec<i32>, group_size: i32) -> bool {
        use std::collections::HashMap;
        let mut table = [0; 10000 + 1];
        hand.sort_unstable();
        for h in &hand{
            table[*h as usize] += 1;
        }
        let remainder = hand.len() as i32 %  group_size;
        if remainder > 0 { return false}
        for g in 0..(hand.len() as i32 / group_size) {

            let mut prev = table.iter().position(|i| *i != 0).unwrap();
            // [0, 1, 2,2,2,1]
            let mut gz = 1;
            table[prev] -= 1;
            while gz < group_size {

                //  all increments should be one
                if table[prev + 1] < 1 { return false}
                table[prev + 1] -= 1;
                prev += 1;
                gz += 1;
            }
        }

        true

        
    }
}
