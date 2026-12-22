struct StockSpanner {
    stack : Vec<i32>
}

impl StockSpanner {
    pub fn new() -> Self {

        Self {
            stack : Vec::new()
        }
    }

    pub fn next(&mut self, price: i32) -> i32 {

        self.stack.push(price);
        let mut i = self.stack.len() as i32 -1;
        while i >= 0 && self.stack[i as usize] <= price {
            i -= 1;
        }
        self.stack.len() as i32  - 1 -i
    }
}
