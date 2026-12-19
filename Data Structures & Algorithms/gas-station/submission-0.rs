impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {


        //   1. from the current point can it reach next
        //   2. If the net sum is >= o then we can reach everything
        let mut current_fuel = 0;
        let mut net_fuel = 0;
        let mut start_ptr = 0;

        for i in 0..gas.len() {
            let g = gas[i];
            let nc = cost[i];
            if ((current_fuel + g ) - nc) < 0 {
                start_ptr = ((i+1) % gas.len()) as i32;
                current_fuel = 0;
            } else {
                current_fuel += g;
                current_fuel -= nc;
            }
            net_fuel += (g - nc);
        }
        if net_fuel >= 0 { return start_ptr} else { -1}
    }
}
