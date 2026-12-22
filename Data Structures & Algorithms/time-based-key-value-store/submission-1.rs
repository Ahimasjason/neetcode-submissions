    use std::collections::{HashMap, BTreeMap};

    struct TimeMap {

        map : HashMap<String, BTreeMap<i32, String>>
    }

impl TimeMap {
    fn new() -> Self {

        Self { map: HashMap::new() }
    }

    fn set(&mut self, key: String, value: String, timestamp: i32) {

        self.map.entry(key).or_default().insert(timestamp, value);
    }

    fn get(&self, key: String, timestamp: i32) -> String {

        match self.map.get(&key) {
            Some(bt) => {
                if let Some(latest) = bt.range(..=timestamp).next_back() {
                    return latest.1.clone()
                }
                String::new()
                
            },
            None => String::new()
        }
    }
}