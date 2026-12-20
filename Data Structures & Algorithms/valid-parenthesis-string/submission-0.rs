impl Solution {
    pub fn check_valid_string(s: String) -> bool {

        let mut star = 0;
        let mut open = 0;
        let mut close = 0;

        for c in s.chars() {

            match c {
                '*'  => star += 1,
                '(' => open += 1,
                ')' => {
                    close += 1;
                    if close > open + star {return false}
                    
                    
                },
                _ => {}
            }
        }

        star = 0;
        open = 0;
        close = 0;
        for c in s.chars().rev() {
            match c {
                '*'  => star += 1,
                '(' => {
                    open += 1;
                    if open > close + star {return false}
                },
                ')' => {
                    close += 1;
                    
                },
                _ => {}
            }
        }
        true
    }
}
