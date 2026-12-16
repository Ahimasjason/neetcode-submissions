use std::collections::HashMap;


struct Entry<K,V> {
    key: K, val:V, freq:usize, prev: Option<usize>, next: Option<usize>
}
impl <K,V> Entry<K,V> {

    fn new(key : K, val: V) -> Self {
        Self {key, val, freq:0, prev: None, next : None}
    }
}


#[derive(Default)]
struct Bucket {
    head : Option<usize>,
    tail :  Option<usize>
}

impl Bucket {

    fn unlink<K,V>(&mut self, slots: &mut [Entry<K,V>], idx : usize){
        let prev = slots[idx].prev.take();
        let next = slots[idx].next.take();

        if let Some(np) = next {
            slots[np].prev = prev
        } else {
            self.tail = prev;
        }

        if let Some(pp) = prev {
            slots[pp].next = next;
        } else {
            self.head = next;
        }
    }

    fn link_front<K,V>(&mut self, slots: &mut [Entry<K,V>], idx: usize) {
        let old_head = self.head;
        slots[idx].next = old_head;

         if let Some(oh) = old_head {
            slots[oh].prev = Some(idx);
         } else {
            self.tail = Some(idx)
         }
        slots[idx].prev = None;
        self.head = Some(idx);
    }
}


struct LFUCache {

    map : HashMap<i32, usize>,
    slots: Vec<Entry<i32, i32>>,
    min_freq : usize,
    freq_map : HashMap<usize, Bucket>,
    cap : usize
}

impl LFUCache {
    pub fn new(capacity: i32) -> Self {
        assert!(capacity > 0 , "cap should be gt  0");
        Self {
            map : HashMap::new(),
            slots : Vec::new(),
            min_freq: 0,
            freq_map : HashMap::new(),
            cap : capacity as usize,
        }
    }

    fn promote(&mut self, idx: usize){
        let old_freq = self.slots[idx].freq;
        let new_freq  = old_freq + 1;

        let del_bucket = if let Some(bucket) = self.freq_map.get_mut(&old_freq) {
            bucket.unlink(&mut self.slots, idx);
            bucket.head.is_none()
        } else {false};

        if del_bucket {
            self.freq_map.remove(&old_freq);
            if self.min_freq == old_freq{
                self.min_freq = new_freq;
            }
        }
        self.freq_map.entry(new_freq).or_default().link_front(&mut self.slots, idx);
        self.slots[idx].freq = new_freq;
    }

    pub fn get(&mut self, key: i32) -> i32 {

        match self.map.get(&key){
            Some(&slot) => {

                let val = self.slots[slot].val;
                self.promote(slot);
                val
            },
            None => -1
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        match self.map.get(&key) {
            Some(&slot) => {
                self.slots[slot].val = value;
                self.promote(slot);
                return
            },
            None => {
                let entry = Entry::new(key, value);
                if self.cap == self.slots.len() {
                    let low_freq = self.min_freq;
                    let bucket = self.freq_map.get_mut(&low_freq).unwrap();
                    let tail = bucket.tail.unwrap();
                    bucket.unlink(&mut self.slots, tail);
                    if bucket.head.is_none() {
                        self.freq_map.remove(&low_freq);
                    }
                    self.map.remove(&self.slots[tail].key);
                    self.slots[tail].key = key;
                    self.slots[tail].val = value;
                    self.slots[tail].freq = 0;
                    self.promote(tail);
                    self.map.insert(key, tail);
                    self.min_freq = 1;
                    return;
                }
                let len = self.slots.len();
                self.slots.push(entry);
                self.map.insert(key, len);
                self.promote(len);
                self.min_freq = 1;
                return
            }
        }
    }
}
