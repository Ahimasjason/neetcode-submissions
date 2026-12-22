impl Solution {
    pub fn is_n_straight_hand(hand: Vec<i32>, group_size: i32) -> bool {

        let tl = hand.len();

        let  mut counter = vec![0;10000 + 1];

        for h in hand {
            counter[h as usize] += 1;
        }

        if (tl as i32 % group_size ) != 0 {
            return false
        }

        let tg = tl / group_size as usize;

        for _ in 0..tg {

            let idx = counter.iter().position(|&n| n != 0).unwrap();
            let mut prev = idx;
            let mut gz = 1;
            counter[prev as usize ] -= 1;
            while gz < group_size {

                if counter[prev as usize + 1] == 0 {
                    return false

                }
                counter[prev as usize + 1] -= 1;
                prev += 1;
                gz += 1;
            }
        }
        true
    }
}
