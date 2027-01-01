//! # Rc Smart Pointer

use crate::m02_smart_pointers::u06_rc_smart_pointer::List::{Cons, Nil};
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

fn rc_smart_pointer_definition() {
    let n1 = r#"
	---
	pod: Graph Data Structure
	- Multiple edges or pointers that may point to the same node
	- A node is conceptually owned by all the edges that point to it
	- A node shouldn't be cleaned up unless it doesn't have any edges pointing to it, and so has no owners

	pod: Reference Counting Smart Pointer
	- To enable multiple ownership explicitly
	- Using the `clone()` method and a reference to the smart pointer
	- Using the `Rc::strong_count()` method to know the current owner/reference count
	---"#;
    println!("{n1}");

    println!("Rc Smart Pointer");
    let l1 = Rc::new(Cons(1, Rc::new(Cons(2, Rc::new(Nil)))));
    println!(" > outer: l1: {l1:?}");
    println!(" > outer: count: {}", Rc::strong_count(&l1));

    let l2 = Rc::new(Cons(3, Rc::clone(&l1)));
    println!(" > outer: l2: {l2:?}");
    println!(" > outer: count: {}", Rc::strong_count(&l1));

    {
        let l3 = Rc::new(Cons(4, Rc::clone(&l1)));
        println!(" > inner: l3: {l3:?}");
        println!(" > inner: count: {}", Rc::strong_count(&l1));
    } // l3 dropped here

    println!(" > outer: count: {}", Rc::strong_count(&l1));
}

fn rc_smart_pointer_owned() {
    println!("Rc Smart Pointer Owned");
    let rc1 = Rc::new(String::from("Hello, Ferris!"));
    println!(" > rc1: {rc1:?} (owner)");

    let rc2 = rc1.clone();
    println!(" > rc2: {rc2:?} (new owner)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_rc_smart_pointer_definition() {
        rc_smart_pointer_definition();
    }

    #[test]
    fn run_rc_smart_pointer_owned() {
        rc_smart_pointer_owned();
    }
}
