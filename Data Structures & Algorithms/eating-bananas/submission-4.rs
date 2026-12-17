

impl Solution {
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        let max = piles.iter().max().unwrap();
        
        let mut lo = 1;
        let mut hi = *max;
        while lo <= hi {

            let curr_rate = lo + (hi - lo) / 2;

            let hrs = piles.iter().map(|&banana| (banana as u64).div_ceil(curr_rate as u64)).sum::<u64>() ; 

            if hrs <= h as u64 {
                hi = curr_rate - 1;
                
            } else {
                lo = curr_rate + 1
            }

        

        }
        lo
    }
}
