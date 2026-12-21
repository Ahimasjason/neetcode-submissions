use std::collections::HashMap;


struct Entry<K,V>{
    key : K, val: V, next : Option<usize>, prev : Option<usize>
}

impl <K,V> Entry<K,V> {
    fn new(k :K, v:V) -> Self {
        Self { key: k, val : v, next: None, prev: None}
    }
}

struct LRUCache {

    map : HashMap<i32, usize>,
    slots : Vec<Entry<i32, i32>>,
    head : Option<usize>,
    tail : Option<usize>,
    cap : usize
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        assert!(capacity > 0, "cap should not be zero");
        Self {
            map : HashMap::new(),
            slots : Vec::new(),
            cap : capacity as usize,
            head : None,
            tail :None
        }
    }

    fn unlink(&mut self, idx: usize){

        let prev = self.slots[idx].prev.take();
        let next = self.slots[idx].next.take();


        // A -> B -> C
        if let Some(pi) = prev {
            self.slots[pi].next = next;
        } else {
            self.head = next;
        }

        if let Some(ni) = next {
            self.slots[ni].prev = prev;
        } else {
            self.tail  = prev;
        }
    }

    fn link_front(&mut self, idx: usize) {
        let old_head = self.head.take();
        self.slots[idx].next = old_head;
        if let Some(oh) = old_head {
            self.slots[oh].prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
        self.slots[idx].prev.take();
        self.head = Some(idx);
    }

    fn set_head(&mut self, idx: usize){
        if self.head != Some(idx) {
            self.unlink(idx);
            self.link_front(idx);
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        match self.map.get(&key) {
            Some(&idx) => {
                let val = self.slots[idx].val;
                self.set_head(idx);
                val
            },
            None => -1
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {

        match self.map.get(&key) {
            Some(&idx) => {
                self.slots[idx].val = value;
                self.set_head(idx);
                return

            },
            None => {
                // let entry = Entry::new(key, value);

                if self.cap == self.slots.len() {
                    let tail = self.tail.unwrap();
                    self.unlink(tail);
                    self.map.remove(&self.slots[tail].key);
                    self.slots[tail].key = key;
                    self.slots[tail].val = value;
                    self.map.insert(key, tail);
                    self.link_front(tail);
                    return;
                }

                let l = self.slots.len();
                self.slots.push(Entry::new(key, value));
                self.map.insert(key, l);
                self.link_front(l);

            }
        }
    }
}
