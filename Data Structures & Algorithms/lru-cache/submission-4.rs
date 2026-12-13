use std::collections::HashMap;
struct Node<K, V> {
    key : K,
    val : V,
    prev : Option<usize>,
    next : Option<usize>,
}

struct LRUCache{

    map : HashMap<i32,usize>,
    order : Vec<Node<i32, i32>>,
    head : Option<usize>,
    tail : Option<usize>,
    capacity : usize

}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        assert!(capacity != 0);
        Self {

            map : HashMap::new(),
            order : Vec::new(),
            head : None,
            tail : None,
            capacity: capacity as usize
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {

        match self.map.get(&key) {
            Some(&idx) => {

                let val = self.order[idx].val;
                self.move_to_front(idx);
                val
            },
            None => { -1 }
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {

        match self.map.get(&key) {
            Some(&idx) => {

                self.order[idx].val = value;
                self.move_to_front(idx);

            },
            None => {
                let node = Node {key, val: value, prev : None, next : None};
                let slot = if self.map.len() == self.capacity {
                    // 
                    let tail = self.tail.unwrap();
                    self.map.remove(&self.order[tail].key);
                    self.unlink(tail);
                    self.order[tail] = node;
                    self.map.insert(key, tail);
                    tail
                } else {

                    let ptr = self.order.len();
                    self.order.push(node);
                    self.map.insert(key, ptr);
                    ptr
                };

                self.link_front(slot);
            }
        }
       
    }

    fn move_to_front(&mut self, slot: usize) {
       
       if self.head != Some(slot) {
            self.unlink(slot);
            self.link_front(slot);
       }
        
    }


    fn unlink(&mut self, slot:  usize) {
        //  A -> B -> C
        let next = self.order[slot].next;
        let prev = self.order[slot].prev;

        
        if let Some(nptr) = next {
            self.order[nptr].prev =  prev
        } else {
            self.tail = prev;
        }


        if let Some(pptr) = prev {
            self.order[pptr].next = next;
        } else {
            self.head = next;
        }
       
    }

    fn link_front(&mut self, slot: usize) {
        
        let old_head = self.head;
        self.order[slot].prev = None;
        self.order[slot].next = old_head;

        if let Some(op) = old_head {
            self.order[op].prev = Some(slot)
        } else {
            self.tail = Some(slot);
        }
        self.head = Some(slot);
    }
}