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
        println!(" > impl: push_front");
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
        println!(" > impl: push_back");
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

    fn remove_front(&mut self) {
        println!(" > impl: remove_front");
        if self.head.is_none() {
            println!(" > impl: list is empty");
        } else {
            self.head
                .take()
                .map(|old_head| match old_head.borrow_mut().next.take() {
                    Some(new_head) => {
                        new_head.borrow_mut().prev.take();
                        self.head = Some(new_head);
                        self.head.clone()
                    }
                    None => {
                        self.tail.take();
                        println!(" > impl: list is empty after removal");
                        None
                    }
                });
        }
    }

    fn remove_back(&mut self) {
        println!(" > impl: remove_back");
        if self.tail.is_none() {
            println!(" > impl: list is empty");
        } else {
            self.tail
                .take()
                .map(|old_tail| match old_tail.borrow_mut().prev.take() {
                    Some(new_tail) => {
                        new_tail.borrow_mut().next.take();
                        self.tail = Some(new_tail);
                        self.tail.clone()
                    }
                    None => {
                        self.head.take();
                        println!(" > impl: list is empty after removal");
                        None
                    }
                });
        }
    }

    fn print(&self) {
        println!(" > impl: print");
        if self.head.is_none() {
            println!(" > []");
            return;
        }
        let mut traversal = self.head.clone();
        while traversal.is_some() {
            println!(" > {}", traversal.as_ref().unwrap().borrow().element);
            traversal = traversal.unwrap().borrow().next.clone();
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

    let mut l1: List<i32> = List::new();
    println!(" > l1: {l1:?}");
    l1.remove_front();
    l1.remove_back();
    l1.print();

    l1.push_front(20);
    l1.print();

    l1.push_front(50);
    l1.print();

    l1.remove_front();
    l1.print();

    l1.push_back(99);
    l1.print();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_doubly_list() {
        doubly_list();
    }
}
