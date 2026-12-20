use std::cell::RefCell;
use std::rc::Rc;

/*
// Definition for a Node.
#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub val: i32,
    pub neighbors: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    #[inline]
    pub fn new(val: i32) -> Self {
        Node {
            val,
            neighbors: Vec::new(),
        }
    }
}
*/

impl Solution {
    pub fn clone_graph(node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<Node>>> {



    use std::collections::HashMap;

    let mut map = HashMap::new();
    
    fn dfs(node: Rc<RefCell<Node>>, map : &mut HashMap<i32, Rc<RefCell<Node>>>) -> Rc<RefCell<Node>> {

        let n1 = Rc::new(RefCell::new(Node::new(node.borrow().val)));

        let mut childrens = vec![];
        map.insert(node.borrow().val, n1.clone());

        for children in &node.borrow().neighbors {

            match map.get(&children.borrow().val) {
                Some(child) => {
                    childrens.push(child.clone());
                },
                None => {
                    let child = dfs(children.clone(), map);
                    childrens.push(child);
                }
            }
        }
        n1.borrow_mut().neighbors = childrens;
        n1
    }

    if let Some(node) = node {
        Some(dfs(node, &mut map))
    } else {
        None
    }
    }
}
