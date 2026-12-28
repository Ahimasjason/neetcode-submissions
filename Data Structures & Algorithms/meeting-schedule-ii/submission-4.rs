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
    pub fn min_meeting_rooms(intervals: Vec<Interval>) -> i32 {

       
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;

        let mut heap = BinaryHeap::<Reverse<i32>>::new();

        let mut  intervals = intervals;
        intervals.sort_by(|i1, i2| i1.start.cmp(&i2.start) );

        for int in intervals {

            if let Some(&prev) = heap.peek() {

                if int.start < prev.0 {
                    heap.push(Reverse(int.end));
                } else {
                    heap.pop();
                    heap.push(Reverse(int.end));
                }
            } else {
                heap.push(Reverse(int.end));
            }
        } 

        heap.len() as i32
    }
}
