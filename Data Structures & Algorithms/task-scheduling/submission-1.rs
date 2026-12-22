impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {

    use std::collections::HashMap;
    use std::collections::BinaryHeap;

    let mut heap = tasks.into_iter().fold(HashMap::<char, i32>::new(), |mut map, task| {
        *map.entry(task).or_default() += 1;
        map
    })
    .values()
    .map(|&count| count )
    .collect::<BinaryHeap<_>>();


    let mut time = 0;

    let mut deque = std::collections::VecDeque::<(i32, i32)>::new();

    while deque.len() > 0 || heap.len() > 0 {

        time += 1;

        if let Some(task) = heap.pop() {
            let task = task -1;
            if task > 0 {
                //  do not run task again just schedule it later
                deque.push_back((task, time + n));
            }
        }

        if !deque.is_empty() {

            let (task, sched_at) = deque.front().unwrap();
            if time >= *sched_at  {
                heap.push(*task);
                deque.pop_front();
            } else if heap.is_empty() {
                time = *sched_at;
                heap.push(*task);
                deque.pop_front();
            }
        }
    }

    time
    }
}
