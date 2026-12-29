//! #  Singly Link List

use lazy_static::lazy_static;

type Pointer = Option<Box<Node>>;

#[derive(Debug)]
struct Node {
    element: i32,
    next: Pointer,
}

#[derive(Debug)]
struct LinkList {
    head: Pointer,
}

impl LinkList {
    fn empty_list() -> LinkList {
        println!(" > func: empty list");
        LinkList { head: None }
    }

    fn add(&mut self, element: i32) {
        let previous_head: Option<Box<Node>> = self.head.take();
        let new_head = Box::new(Node {
            element: element,
            next: previous_head,
        });

        println!(" > func: added: {element}");
        self.head = Some(new_head);
    }

    fn remove(&mut self) -> Option<i32> {
        let previous_head = self.head.take();
        match previous_head {
            None => None,
            Some(old_head) => {
                println!(" > func: removed: {}", old_head.element);
                self.head = old_head.next;
                Some(old_head.element)
            }
        }
    }

    fn peek(&self) -> Option<i32> {
        match &self.head {
            Some(node) => {
                println!(" > func: peek: {node:?}");
                Some(node.element)
            }
            None => None,
        }
    }

    fn print(&self) {
        println!(" > func: print");
        let mut traversal = &self.head;
        loop {
            match traversal {
                Some(node) => {
                    println!(" > {}", node.element);
                    traversal = &node.next;
                }
                None => break,
            }
        }
    }
}

fn singly_definition() {
    let n1 = r#"
	---
	pod: Linked List
	- Unidirectional: it can be traversed in only one direction from Head to the last node which is also called as a Tail
	- Each element in a Linked List is called a Node
	- A single node contains data and a pointer to the next node
	- The `match` expression within list implementation transfers ownership
	- The `take` function takes the value out of the option, leaving a None in its place
	---"#;
    println!("{n1}");

    println!("Linked List");

    let list1 = LinkList { head: None };
    println!(" > list1: {list1:?}");

    let list2 = LinkList {
        head: Some(Box::new(Node {
            element: 20,
            next: None,
        })),
    };
    println!(" > list2: {list2:?}");
}

fn singly_functions() {
    println!("List Functions");

    let mut list1 = LinkList::empty_list();
    println!(" > main: list1: {list1:?}");
    list1.print();

    list1.add(10);
    list1.add(20);
    list1.add(30);
    list1.add(40);
    println!(" > main: list1: {list1:?}");

    let res1 = list1.remove();
    println!(" > main: res1: {res1:?}");
    println!(" > main: list1: {list1:?}");

    let res2 = list1.peek();
    println!(" > main: res2: {res2:?}");
    println!(" > main: list1: {list1:?}");

    list1.print();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_singly_definition() {
        singly_definition();
    }

    #[test]
    fn run_singly_functions() {
        singly_functions();
    }
}
