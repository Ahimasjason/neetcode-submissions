impl Solution {
    pub fn check_valid_string(s: String) -> bool {

        let mut oc = 0;
        let mut cc = 0;
        let mut sc = 0;



        for c in s.bytes() {

            match c {
                b'(' => {
                    oc += 1;
                },
                b'*' => {
                    sc += 1;
                },
                b')' => {
                   cc += 1;
                   if cc > (oc + sc) {
                        return false
                   } 
                },
                _ => {}
            }
        }

        oc = 0;
        sc = 0;
        cc = 0;
        for c in s.bytes().rev() {
            match c {
                b'(' => {
                    oc += 1;
                    if oc > (sc + cc) { return false}
                },
                b'*' => {
                    sc += 1;
                },
                b')' => {
                   cc += 1;
                   
                },
                _ => {}
            }
        }
        
        true
    }
}
