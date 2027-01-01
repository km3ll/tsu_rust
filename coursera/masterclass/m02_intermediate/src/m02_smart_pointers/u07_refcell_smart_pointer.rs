//! # RefCell Smart Pointer

use std::cell::{RefCell, RefMut};
use std::rc::Rc;

fn refcell_definition() {
    let n1 = r#"
	---
	pod: RefCell Smart Pointer
	- A single ownership over the data it holds
	- Enforces the borrowing rules at runtime
	- Allows interior mutability
	- Implements the `Deref` trait
	---"#;
    println!("{n1}");

    println!("RefCell Smart Pointer");
    let rc1 = RefCell::new(10);
    println!(" > rc1: {rc1:?}");

    let ref1 = rc1.borrow();
    println!(" > ref1: {ref1:?}");

    let ref2 = rc1.borrow();
    println!(" > ref2: {ref2:?}");

    println!(" > mut ref3: panics");
    let ref3 = rc1.borrow_mut(); // panic: RefCell already borrowed
}

fn refcell_drop() {
    println!("RefCell Smart Pointer");
    let rc1 = RefCell::new(10);
    println!(" > rc1: {rc1:?}");

    let ref1 = rc1.borrow();
    println!(" > ref1: {ref1:?}");

    let ref2 = rc1.borrow();
    println!(" > ref2: {ref2:?}");

    drop(ref1);
    println!(" > ref1: drop");

    drop(ref2);
    println!(" > ref2: drop");

    let ref3 = rc1.borrow_mut();
    println!(" > mut ref3: {ref3:?}");
}

fn refcell_drop_code_block() {
    println!("RefCell Smart Pointer");
    let rc1 = RefCell::new(10);
    println!(" > outer rc1: {rc1:?}");

    {
        let ref1 = rc1.borrow();
        println!(" > inner ref1: {ref1:?}");

        let ref2 = rc1.borrow();
        println!(" > inner ref2: {ref2:?}");
    }

    let ref3 = rc1.borrow_mut();
    println!(" > outer mut ref3: {ref3:?}");
}

fn refcell_mutability() {
    println!("RefCell Smart Pointer");
    let rc1: RefCell<i32> = RefCell::new(10);
    println!(" > rc1: {rc1:?}");

    let mut ref1: RefMut<i32> = rc1.borrow_mut();
    println!(" > mutable ref1: {ref1:?}");

    *ref1 = 99;
    println!(" > rc1: {rc1:?}");

    drop(ref1);
    println!(" > mutable ref1: drop");

    println!(" > rc1: {rc1:?}");
}

fn refcell_and_rc() {
    println!("RefCell and RC Smart Pointers");
    let owner1: Rc<RefCell<String>> = Rc::new(RefCell::new(String::from("Ferris")));
    println!(" > owner1: {owner1:?}");

    let owner2: Rc<RefCell<String>> = Rc::clone(&owner1);
    println!(" > owner2: {owner2:?}");

    println!(" > *owner2.borrow_mut()");
    *owner2.borrow_mut() = String::from("Hello, Motto!");

    println!(" > owner1: {owner1:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn run_refcell_definition() {
        refcell_definition();
    }

    #[test]
    fn run_refcell_drop() {
        refcell_drop();
    }

    #[test]
    fn run_refcell_drop_code_block() {
        refcell_drop_code_block();
    }

    #[test]
    fn run_refcell_mutability() {
        refcell_mutability();
    }

    #[test]
    fn run_refcell_and_rc() {
        refcell_and_rc();
    }
}
