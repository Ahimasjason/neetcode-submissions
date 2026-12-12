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

        if let Some(&slot) = self.map.get(&key) {
            let val = self.order[slot].val;
            self.move_to_front(slot);
            return val
        }
        return -1
    }

    pub fn put(&mut self, key: i32, value: i32) {

        match self.map.get(&key) {
            Some(&idx) => {
                self.order[idx].val = value;
                self.move_to_front(idx);
            },
            None => {
                let node = Node {key: key, val : value , prev : None, next : None};
                let slot = if self.order.len() == self.capacity {
                    //  remove the 
                    let tail_ptr = self.tail.unwrap();
                    self.map.remove(&self.order[tail_ptr].key);
                    //  unlink the tail
                    self.unlink(tail_ptr);
                    self.order[tail_ptr] = node;
                    self.map.insert(key, tail_ptr);
                    tail_ptr
                } else {
                    let slot = self.order.len();
                    self.order.push(node);
                    self.map.insert(key, slot);
                    slot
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

        // 
        let next = self.order[slot].next;
        let prev = self.order[slot].prev;

        // if the next is none then update the self.tail pointer
        if let Some(next_ptr) = next {
            self.order[next_ptr].prev  = prev;
        } else {
            self.tail = prev;
        }

        //  if the previous is none then slot is head
        if let Some(pre_ptr) = prev {
            self.order[pre_ptr].next = next;
        } else {
            self.head = next;
        }
    }

    fn link_front(&mut self, slot: usize) {
        // A -> B -> C
        // link_front(C)
        //  C -> A -> B
        //  C->next = head
        //  head->prev = C
        let old_head = self.head;
        self.order[slot].prev = None;
        self.order[slot].next = old_head;

        if let Some(old_ptr) = old_head {
            self.order[old_ptr].prev = Some(slot);
        } else {
            self.tail = Some(slot);
        }

        self.head = Some(slot)
    }
}