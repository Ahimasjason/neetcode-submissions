use std::collections::HashMap;
    use std::collections::LinkedList;


    // A -> B
    struct Node {
        key: i32,
        val: i32,
        freq: usize,
    }

    struct LFUCache {
        freq_map: HashMap<usize, LinkedList<i32>>,
        low_freq: usize,
        map: HashMap<i32, Node>,
        cap: usize,
    }

    impl LFUCache {
        pub fn new(capacity: i32) -> Self {
            assert!(capacity != 0);

            Self {
                freq_map: HashMap::new(),
                low_freq: 0,
                map: HashMap::new(),
                cap: capacity as usize,
            }
        }

        fn bump(&mut self, key: i32) {
            let freq = self.map[&key].freq;
            // take the item from freq
            let ll = self.freq_map.get_mut(&freq).unwrap();
            ll.extract_if(|val| *val == key).next().unwrap();
            if ll.len() == 0 {
                self.freq_map.remove(&freq);
                if self.low_freq == freq {
                    self.low_freq = freq + 1;
                }
            }
            match self.freq_map.get_mut(&(freq + 1)) {
                None => {
                    let mut ll = LinkedList::new();
                    ll.push_back(key);
                    self.freq_map.insert(freq + 1, ll);
                }
                Some(list) => list.push_back(key),
            }
            self.map.get_mut(&key).unwrap().freq += 1;
        }

        pub fn get(&mut self, key: i32) -> i32 {
            let val = match self.map.get(&key) {
                Some(node) => node.val,
                None => return -1,
            };

            self.bump(key);
            val
        }

        
        pub fn put(&mut self, key: i32, value: i32) {
            let node = Node {
                key,
                val: value,
                freq: 1,
            };
            match self.map.get_mut(&key) {
                Some(node) => {
                    node.val = value;
                    self.bump(key);
                }
                None => {
                    if self.map.len() == self.cap {
                        let ll = self.freq_map.get_mut(&self.low_freq).unwrap();
                        let evicted = ll.pop_front().unwrap();
                        //  delete in map
                        if ll.is_empty() {
                            self.freq_map.remove(&self.low_freq);
                        }
                        self.map.remove(&evicted);
                       

                    }
                    self.map.insert(key, node);
                    self.add_to_freq(key, 1);
                    self.low_freq = 1;
                    
                }
            }
        }

        fn add_to_freq(&mut self, key: i32, freq : usize) {

            match self.freq_map.get_mut(&freq) {
                Some(ll) => ll.push_back(key),
                None => {
                    let mut ll = LinkedList::new();
                    ll.push_back(key);
                    self.freq_map.insert(freq, ll);
                }   
            }
        }
    }