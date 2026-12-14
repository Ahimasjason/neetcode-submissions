
    use std::collections::HashMap;

    struct Entry<K,V> {
        key : K,
        val : V,
        freq : usize,
        next : Option<usize>,
        prev : Option<usize>
    }

    #[derive(Debug, Default)]
    struct Bucket {
        head: Option<usize>,
        tail : Option<usize>
    }
    impl  Bucket  {
        
        fn unlink<K,V>(&mut self, slots: &mut [Entry<K,V>], idx: usize) {
            
            let next = slots[idx].next;
            let prev = slots[idx].prev;

            // A -> B -> C
            match next {
                Some(nptr ) => {
                    slots[nptr].prev = prev;
                },
                None => {
                    self.tail = prev;
                }
            }

            match prev {
                Some(pp) => {
                    slots[pp].next = next;
                },
                None => {
                    self.head = next
                }
            }
            slots[idx].prev = None;
            slots[idx].next = None;
        }

        fn push_front<K,V>(&mut self, slots: &mut [Entry<K,V>], idx: usize){

            // A -> B -> C  , D
            //  D -> A -> B -> C
            slots[idx].prev = None;
            slots[idx].next = self.head;
            match self.head {
                Some(hp) => {
                    slots[hp].prev = Some(idx)
                },
                None => {
                    self.tail = Some(idx)
                }
            }
            self.head = Some(idx);
        }
    }

    struct LFUCache {

        slots : Vec<Entry<i32,i32>>,
        freq_list : HashMap<usize, Bucket>,
        map : HashMap<i32, usize>,
        min_freq : usize,
        cap : usize,
    }

    impl LFUCache {

        fn new(cap : i32) -> Self {
            assert!( cap != 0 , " capacit should not be zero");
            let cap = cap as usize;
            Self { slots: Vec::with_capacity(cap) , freq_list: HashMap::new(), map: HashMap::new(), min_freq: 0, cap  }
        } 

        fn bump(&mut self, idx: usize) {

            let old_freq = self.slots[idx].freq;
            let is_empty = match self.freq_list.get_mut(&old_freq) {
                Some(freq) => {
                    freq.unlink(&mut self.slots, idx);
                    freq.head.is_none()
                },
                None => {
                    //  incease new node it will come with 0
                    false
                }
            };
            let new_freq = old_freq + 1;
            self.freq_list.entry(new_freq).or_default().push_front(&mut self.slots, idx);

            if is_empty {
                self.freq_list.remove(&old_freq);
                if old_freq == self.min_freq {
                    self.min_freq = new_freq
                }
            }
            self.slots[idx].freq = new_freq;
        }

        fn get(&mut self, key : i32) -> i32 {

            match self.map.get(&key) {
                Some(&slot_idx) => {

                    let val = self.slots[slot_idx].val;
                    self.bump(slot_idx);
                    val
                },
                None => -1
            }
        }

        fn put(&mut self, key:  i32, val: i32) {

            match self.map.get(&key) {
                Some(&slot_idx) => {
                    self.slots[slot_idx].val = val;
                    self.bump(slot_idx);
                },
                None => {

                    let entry = Entry { key, val, freq : 0, next: None, prev: None };

                    if self.slots.len() == self.cap {
                        // remove the node which is min freq
                        if let Some(bucket) = self.freq_list.get_mut(&self.min_freq) {
                            //  this will never be empty unwrap is safe
                            let idx = bucket.tail.unwrap();
                            // add the entry to expired idx
                            bucket.unlink(&mut self.slots, idx);
                            if bucket.head.is_none() {
                                self.freq_list.remove(&self.min_freq);
                            }
                            self.map.remove(&self.slots[idx].key);
                            self.slots[idx] = entry;
                            self.bump(idx);
                            self.min_freq = 1;
                            self.map.insert(key, idx);
                            
                            return;
                        }
                        return;
                    }
                    let len =  self.slots.len();
                    self.slots.push(entry);
                    self.bump(len);
                    self.min_freq = 1;
                    self.map.insert(key, len);
                }
            }
        }
    }