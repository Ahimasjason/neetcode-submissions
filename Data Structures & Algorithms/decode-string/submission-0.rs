impl Solution {
    pub fn decode_string(s: String) -> String {

    let mut number_stack = vec![];
    let mut string_stack = vec![];

    let mut current_num = 0;
    let mut current_word = String::new();
    for c in s.chars() {

        if c.is_digit(10) {
            current_num =( 10 * current_num) + c.to_digit(10).unwrap();
        
        } else if c == '[' {
            number_stack.push(current_num);
            string_stack.push(current_word);
            current_word = String::new();
            current_num = 0;
        }else if c == ']' {
            let mut last_word = string_stack.pop().unwrap();
            let count = number_stack.pop().unwrap();
            let nw = current_word.repeat(count as usize);
            last_word.push_str(&nw);
            current_word = last_word;
        } else {
            current_word.push(c);
        }

        
    }
    current_word
    }
}
