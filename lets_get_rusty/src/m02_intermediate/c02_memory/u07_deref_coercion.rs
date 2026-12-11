//! # Deref Coercion

use std::ops::{Deref, DerefMut};

#[derive(Debug)]
struct MySmartPointer<T> {
    value: T,
}

impl<T> MySmartPointer<T> {
    fn new(value: T) -> MySmartPointer<T> {
        println!(" > impl> new()");
        MySmartPointer { value }
    }
}

impl<T> Deref for MySmartPointer<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        println!(" > impl: deref()");
        &self.value
    }
}

impl<T> DerefMut for MySmartPointer<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        println!(" > impl: deref_mut()");
        &mut self.value
    }
}

fn print_ref(s: &str) {
    println!(" > func: ref s: {s}");
}

fn deref_coercion_base() {
    let n1 = r#"
    ---
    pod: DeRef Coercion (DeReference)
    - The type we're passing in is different from the type accepted
    - To coerce a reference of one type into a reference of another type `&Box -> &String -> &str`
    - Only works on types that implement the `Deref` and `DerefMut` traits
    - The compiler generates this sequence of deref calls implicitly
    - `Deref` and `DerefMut` should only be implemented on smart pointer types
    - DeRef operator is (`*`)
    ---"#;
    println!("{n1}");

    println!("DeRef Coercion");
    let s1: Box<String> = Box::new("Hello Ferris".to_owned());
    println!(" > main: s1: {s1:?}");
    print_ref(&s1);
}

fn deref_coercion_my_smart_pointer() {
    // &MySmartPointer -> &Box -> &String -> &str
    println!("DeRef Coercion MySmartPointer");

    let s1: MySmartPointer<Box<String>> = MySmartPointer::new(Box::new("Hello Ferris".to_owned()));
    println!(" > main: s1: {s1:?}");
    print_ref(&s1);
}

fn deref_coercion_deref_operator_immutable() {
    println!("Immutable DeRef Coercion");

    let s1: MySmartPointer<Box<String>> = MySmartPointer::new(Box::new("Hello Ferris".to_owned()));
    println!(" > main: s1: {s1:?}");
    print_ref(&s1);

    let s2: &MySmartPointer<Box<String>> = &(s1);
    println!(" > main: s2: {s2:?}");
    print_ref(s2);

    // One Dereference operator (*)
    let s3: &Box<String> = &*(s1);
    println!(" > main: one deref operator s3: {s3:?}");
    print_ref(&s3);

    // Two Dereference operators (**)
    let s4: &String = &(**s1);
    println!(" > main: two deref operators s4: {s4:?}");
    print_ref(s4);

    let s5: &str = &(***s1);
    println!(" > main: three deref operators s5: {s5:?}");
    print_ref(s5);
}

fn deref_coercion_deref_operator_mutable() {
    println!("Mutable DeRef Coercion");

    let mut s1: MySmartPointer<Box<String>> =
        MySmartPointer::new(Box::new("Hello Ferris".to_owned()));
    println!(" > main: s1: {s1:?}");
    print_ref(&mut s1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_deref_coercion_base() {
        deref_coercion_base();
    }

    #[test]
    fn run_deref_coercion_my_smart_pointer() {
        deref_coercion_my_smart_pointer();
    }

    #[test]
    fn run_deref_coercion_deref_operator_immutable() {
        deref_coercion_deref_operator_immutable();
    }

    #[test]
    fn run_deref_coercion_deref_operator_mutable() {
        deref_coercion_deref_operator_mutable();
    }
}
