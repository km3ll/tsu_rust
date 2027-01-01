//! # Generics and Deref Coercion in Smart Pointers

use std::fmt::Debug;
use std::ops::Deref;

#[derive(Debug)]
struct MySmartPointer<T: Debug> {
    value: T,
}

impl<T: Debug> MySmartPointer<T> {
    fn new(value: T) -> MySmartPointer<T> {
        MySmartPointer { value }
    }
}

impl<T: Debug> Deref for MySmartPointer<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        println!(" > impl: deref: {:?}", self);
        &self.value
    }
}

impl<T: Debug> Drop for MySmartPointer<T> {
    fn drop(&mut self) {
        println!(" > impl: drop: {:?}", self);
    }
}

fn greet(name: &str) {
    println!(" > func: hello {name}");
}

fn generics_definition() {
    println!("Generics");

    let mp1 = MySmartPointer::new("Ferris");
    println!(" > main: mp1: {mp1:?}");
    greet(&mp1);
}

fn generics_deref() {
    let n1 = r#"
	---
	pod: Deref Coercion
	- Can be called specifically using the start `*` operator
	---"#;
    println!("{n1}");

    let mp1 = MySmartPointer::new(vec![1, 2, 3, 4]);
    println!(" > main: mp1: {mp1:?}");
    println!(" > main: &*mp1");
    for elem in &*mp1 {
        println!("   > {elem}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_generics_definition() {
        generics_definition();
    }

    #[test]
    fn run_generics_deref() {
        generics_deref();
    }
}
