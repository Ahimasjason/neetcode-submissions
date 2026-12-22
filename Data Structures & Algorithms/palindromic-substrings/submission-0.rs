impl Solution {
    pub fn count_substrings(s: String) -> i32 {
        let by = s.into_bytes();
    let mut max = 0;

    for i in 0..by.len() {

        let mut left = i as i32;
        let  mut right  = i as i32;
        while (left >= 0) &&  ((right as usize) < by.len()) && by[right as usize] == by[ left as usize] {
            left -= 1;
            right += 1;
            max += 1;
        }


        let mut left1 = i as i32;
        let  mut right1  = i   as i32 + 1;
        while (left1 >= 0) &&  ((right1 as usize) < by.len()) && by[right1 as usize] == by[ left1 as usize] {
            left1 -= 1;
            right1 += 1;
            max += 1;
        } 

        // "a" , r = 1, l = -1 , 1 - (-1) -1 1 + 1 -1
        // r = 5 , l = 2  , r - l -1 5 - 2 -1 = 3 
        // let len1 = (right - 1)  - (left + 1) + 1;
        // let len2 = (right1 -1)  - (left + 1) + 1;
        // if len1 >= 1 {max += 1};
        // if len2 >= 1{max += 1};

    }

    max
    }
}
