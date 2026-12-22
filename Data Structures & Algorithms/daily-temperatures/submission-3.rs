impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut res = vec![0; temperatures.len()];

    let mut stack  = vec![];
    
    for i in 0..temperatures.len() {

        while !stack.is_empty() && temperatures[i] > temperatures[*stack.last().unwrap()]{
            let li =  stack.pop().unwrap();
            let dif  = i - li;
            res[li] = dif as i32;
        }

        stack.push(i);
    }

    res
    }
}
