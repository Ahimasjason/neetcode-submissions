impl Solution {
    pub fn is_robot_bounded(instructions: String) -> bool {

        let (mut dx, mut dy) = (0,1);
        let (mut start, mut end) = (0,0);

        for dir in instructions.bytes() {

            match dir {
                b'G' => {
                    start += dx;
                    end += dy;
                },
                b'L' => {
                    let tmp = dx;
                    dx = -dy;
                    dy = tmp;
                },
                b'R' => {
                    let tmp = dx;
                    dx = dy;
                    dy = -tmp
                },
                _ => unreachable!()

            }
        }
        (start, end) == (0,0) || (dx, dy) != (0,1)
    }
}
