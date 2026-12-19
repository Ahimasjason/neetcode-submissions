impl Solution {
    pub fn lemonade_change(bills: Vec<i32>) -> bool {

        let mut counter_5 = 0;
        let mut counter_10 = 0;
        let mut sum = 0;
        for bill in bills {
            sum += 5;
            if bill == 5 { counter_5 += 1};
            if bill == 10 { counter_10 += 1};
            let mut balance = bill - 5;
            if balance > sum { return false};

            if balance > 10 && counter_10 > 0 {
                balance -= 10;
                counter_10 -= 1;
            }
            
            if balance > 0 {
                let times = balance / 5;
                if counter_5 < times {
                    return false;
                }
                counter_5 -= times;
                balance -= (5 * times);
            }

            if balance != 0 { return false}
        }
        true
    }
}
