/**
 * Definition of Interval:
 * #[derive(Debug, Clone)]
 * pub struct Interval {
 *     pub start: i32,
 *     pub end: i32,
 * }
 *
 * impl Interval {
 *     pub fn new(start: i32, end: i32) -> Self {
 *         Interval { start, end }
 *     }
 * }
 */

impl Solution {
    pub fn min_meeting_rooms(mut intervals: Vec<Interval>) -> i32 {
        
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;

        let mut rooms = BinaryHeap::<Reverse<i32>>::new();

        intervals.sort_by(| int1, int2| int1.start.cmp(&int2.start));

        for int in intervals {

            if let Some(last_end) = rooms.peek(){
                if last_end.0 > int.start {
                    rooms.push(Reverse(int.end));
                } else {
                    //  last end is less the current start
                    rooms.pop();
                    rooms.push(Reverse(int.end));
                }
            } else {
                rooms.push(Reverse(int.end));
            }
        }



        rooms.len() as i32
    }
}
