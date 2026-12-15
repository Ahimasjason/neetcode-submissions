use std::collections::HashMap;


struct Entry {
    key : i32,
    val : i32,
    prev : Option<usize>,
    next : Option<usize>
}

struct LRUCache {

    map : HashMap<i32, usize>,
    slots : Vec<Entry>,
    head: Option<usize>,
    tail : Option<usize>,
    cap : usize
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        assert!(capacity > 0 , " cap should be gt 0");
        Self {
            map  : HashMap::new(),
            slots : Vec::with_capacity(capacity as usize),
            head : None,
            tail : None,
            cap :  capacity as usize
        }
    }

    fn unlink(&mut self, idx: usize) {

        let prev = self.slots[idx].prev;
        let next = self.slots[idx].next;
        //  A -> B -> C
        // 1 -> B
        //  next -> C
        //  prev -> A
        if let Some(np) = next {
            self.slots[np].prev = prev;
        } else {
            self.tail = prev
        }


        if let Some(pp) = prev {
            self.slots[pp].next = next;
        } else {
            self.head = next
        }
        // self.slots[idx].next = None;
        // self.slots[idx].prev = None;
    }

    fn link_front(&mut self, idx: usize){
        let old_head = self.head;
        //  A -> B -> C
        //  link_front(B)
        // B -> A -> C
        
        if let Some(hp)  =  old_head {
            self.slots[hp].prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }

        self.slots[idx].prev = None;
        self.slots[idx].next = old_head;
        self.head = Some(idx);

    } 


    fn bump(&mut self, idx: usize) {
        if self.head != Some(idx) {
            self.unlink(idx);
            self.link_front(idx);
        }
    }
    pub fn get(&mut self, key: i32) -> i32 {

        match self.map.get(&key) {
            Some(&slot) => {

                let val = self.slots[slot].val;
                self.bump(slot);
                val
            },
            None => {
                -1
            }
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {

        match self.map.get(&key) {
            Some(&slot) => {
                self.slots[slot].val = value;
                self.bump(slot);
                return;
            },
            None => {
                let node = Entry { key, val: value, prev: None, next : None};

                if self.slots.len() == self.cap {

                    let evict = self.tail.unwrap();
                    let evict_key = self.slots[evict].key;
                    self.map.remove(&evict_key);
                    self.unlink(evict);
                    self.slots[evict] = node;
                    self.link_front(evict);
                    self.map.insert(key, evict);
                    return
                } 

                let len  = self.slots.len();
                self.slots.push(node);
                self.link_front(len);
                self.map.insert(key, len);
                return;
            }
        }
    }
}
