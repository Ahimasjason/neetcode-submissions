

impl Solution {
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
         fn eat_by(piles : &Vec<i32>, rate : i32) -> i32 {
            piles.iter().fold(0, |acc, ban| acc + ((*ban + rate -1) / rate))
        }

        let mut right = *piles.iter().max().unwrap();
        let mut left = 1;

        let mut min = right;

        while left < right {

            let rate = left + (right  - left) / 2;

            let th = eat_by(&piles, rate);
            

            if th > h {
                left = rate + 1;
            } else {

                if rate < min {
                    min = rate
                }
                right = rate;
            }
        }
        min
    }
}
