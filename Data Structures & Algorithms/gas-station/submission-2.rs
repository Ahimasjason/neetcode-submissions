impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {


        let mut tank = 0;
        let mut start_point = 0;
        let mut cummulative = 0;
        for station in 0..gas.len() {

            let g = gas[station];
            let c  = cost[station];
            
            tank += g;
            tank -= c;
            cummulative += g;
            cummulative -= c;
            if  tank < 0 {
                tank = 0;
                start_point = (station + 1) % gas.len();
            }
        }

        if cummulative >= 0 {start_point as i32}  else { -1}
    }
}
