impl Solution {
    pub fn longest_palindrome(s: String) -> String {

    let bytes = s.into_bytes();

    let mut rng = (0,0);
    // aba
    for i in 0..bytes.len() {
        let mut left = i as i32;
        let mut right = i as i32;
        let mut max = 0;
        while (left >= 0) && (right as usize) < bytes.len() &&  (bytes[left as usize] == bytes[right as usize]){
            max = max.max((right - left) +1);
            left -= 1;
            right += 1;
        }


        let mut left2 = i as i32;
        let mut right2 = i as i32 + 1;
        let mut max2 = 0;
        while (left2 >= 0) && (right2 as usize) < bytes.len() &&  (bytes[left2 as usize] == bytes[right2 as usize]){
            max2 = max2.max((right2 - left2) +1);
            left2 -= 1;
            right2 += 1;
        }

        if max > ((rng.1 - rng.0)  + 1) || max2 >  ((rng.1 - rng.0)  + 1) {
            if max2 > max {
                rng = (left2 + 1, right2 -1);
            } else {
                rng = (left + 1, right -1)
            }
        }
    }

    bytes[(rng.0 as usize)..(rng.1 as usize + 1)].iter().map(|c| *c as char).collect::<String>()
    }
}
