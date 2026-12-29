//! # Box Smart Pointers and When to Use It

/*
enum List {
    Cons(i32, ListV1),
    Nil
}
error: recursive type `List` has infinite size [E0072]
 */
use List::{Cons, Nil};

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn print_node(list: List) {
    match list {
        Cons(value, tail) => {
            println!(" > {value}");
            print_node(*tail)
        }
        Nil => println!(" > Nil"),
    }
}

fn box_definition() {
    let n1 = r#"
	---
	pod: Enums
	- A data type consisting of a set of named values called elements, members, enumerals, enumerators or variants

	pod: Recursion
	- A programming technique using functions, algorithms, or data types that use themselves one or more times until a specified condition is met
	---"#;
    println!("{n1}");

    println!("Box Smart Pointer");
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!(" > main: list: {list:?}");

    println!(" > main: nodes:");
    print_node(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_box_definition() {
        box_definition();
    }
}
