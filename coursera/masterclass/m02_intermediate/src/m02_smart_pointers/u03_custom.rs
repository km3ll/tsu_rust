//! # Refining Cons List and Custom-Defined Smart Pointers

use crate::m02_smart_pointers::u03_custom::Lista::Cons;
use std::ops::Deref;
use std::pin::Pin;

#[derive(Debug)]
enum Lista {
    Cons(i32, Option<Box<Lista>>),
}

fn print_node(lista: Lista) {
    match lista {
        Cons(value, Some(tail)) => {
            println!(" > {value}");
            print_node(*tail)
        }
        Cons(value, None) => {
            println!(" > {value}, nil");
        }
    }
}

fn custom_cons_list() {
    println!("Cons List");
    let lista = Cons(1, Some(Box::new(Cons(2, Some(Box::new(Cons(3, None)))))));
    println!(" > main: list: {lista:?}");

    println!(" > main: nodes:");
    print_node(lista)
}

#[derive(Debug)]
struct MySmartPointer {
    value: i32,
}

impl MySmartPointer {
    fn new(value: i32) -> MySmartPointer {
        MySmartPointer { value }
    }
}

impl Deref for MySmartPointer {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl Drop for MySmartPointer {
    fn drop(&mut self) {
        println!(" > impl: {:?} dropped", self);
    }
}

fn custom_smart_pointer() {
    let n1 = r#"
	---
	pod: Custom Smart Pointers
	- They implement the Deref and Drop traits

	trait: `Deref`
	- Always returns a reference to the inner value, otherwise the ownership of the inner value would be lost
	---"#;
    println!("{n1}");

    println!("Custom Smart Pointers");

    let val1: i32 = 42;
    println!(" > val1: {val1}");

    let msp1 = MySmartPointer::new(42);
    println!(" > msp1: {msp1:?}");

    println!(" > val1 == *msp1: {}", val1 == *msp1);
}

fn custom_drop() {
    println!("Drop Trait");

    println!(" > outer");
    {
        println!(" > inner");
        let msp2 = MySmartPointer::new(99);
        println!(" > msp2: {msp2:?}");
    }
    println!(" > outer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_custom_cons_list() {
        custom_cons_list();
    }

    #[test]
    fn run_custom_smart_pointer() {
        custom_smart_pointer();
    }

    #[test]
    fn run_custom_drop() {
        custom_drop();
    }
}
