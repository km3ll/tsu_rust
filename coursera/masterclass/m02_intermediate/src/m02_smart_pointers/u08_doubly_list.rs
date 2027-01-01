//! # Doubly Linked List

use std::cell::{Ref, RefCell};
use std::fmt::Display;
use std::rc::Rc;

type Pointer<T> = Option<Rc<RefCell<Node<T>>>>;

#[derive(Debug)]
struct List<T> {
    head: Pointer<T>,
    tail: Pointer<T>,
}

impl<T: Display> List<T> {
    fn new() -> Self {
        List {
            head: None,
            tail: None,
        }
    }

    fn push_front(&mut self, element: T) {
        let new_head = Node::new(element);
        match self.head.take() {
            Some(old_head) => {
                old_head.borrow_mut().prev = Some(new_head.clone());
                new_head.borrow_mut().next = Some(old_head.clone());
                self.head = Some(new_head);
            }
            None => {
                self.head = Some(new_head.clone());
                self.tail = Some(new_head);
            }
        }
    }

    fn push_back(&mut self, element: T) {
        let new_tail = Node::new(element);
        match self.tail.take() {
            Some(old_tail) => {
                old_tail.borrow_mut().next = Some(new_tail.clone());
                new_tail.borrow_mut().prev = Some(old_tail.clone());
                self.tail = Some(new_tail);
            }
            None => {
                self.head = Some(new_tail.clone());
                self.tail = Some(new_tail);
            }
        }
    }
}

#[derive(Debug)]
struct Node<T> {
    element: T,
    next: Pointer<T>,
    prev: Pointer<T>,
}

impl<T: Display> Node<T> {
    fn new(element: T) -> Rc<RefCell<Node<T>>> {
        Rc::new(RefCell::new(Node {
            element,
            next: None,
            prev: None,
        }))
    }
}

fn doubly_list() {
    println!("Doubly List");

    let l1: List<String> = List::new();
    println!(" > l1: {l1:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_doubly_list() {
        doubly_list();
    }
}
