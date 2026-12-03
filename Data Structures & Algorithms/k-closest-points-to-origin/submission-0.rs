use std::collections::BinaryHeap;

impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {

    struct Point {
        x: i32,
        y: i32,
        distance: f64,
    }

    impl Point {
        fn new(x: i32, y: i32) -> Self {
            let distance = ((x * x + y * y) as f64).sqrt();
            Point { x, y, distance }
        }
    }

    let mut point_objects: Vec<Point> = points
        .into_iter()
        .map(|p| Point::new(p[0], p[1]))
        .collect();


    let mut result: Vec<Vec<i32>> = Vec::new();


    point_objects.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    point_objects
        .into_iter()
        .take(k as usize)
        .for_each(|p| result.push(vec![p.x, p.y]));
    result
    }
}
