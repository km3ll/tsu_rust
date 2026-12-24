//! # Concrete Lifetimes

fn concrete_lifetimes() {
    let n1 = r#"
    ---
    pod: Concrete Lifetimes
    - The time during which a value exists at a memory location
    - For instance: heap-allocated Strings
    ---"#;
    println!("{n1}");
}

fn concrete_lifetimes_scope() {
    println!("Concrete Lifetimes");

    let s1 = String::from("Hello, pod!");
    {
        let s2 = "Hello, Ferris!".to_owned();
        println!(" > inner: s2: {s2}");
    } // lifetime of s2 ends here

    println!(" > outer: s1: {s1}");
}

fn concrete_lifetimes_moving() {
    println!("Concrete Lifetimes");

    let s1 = String::from("Hello, pod!");
    println!(" > s1: {s1}");

    let s2 = s1; // lifetime of s1 ends here
    println!(" > s1: lifetime ends");
    println!(" > s2: {s2}");

    // println!("s1: {}", s1); error: borrow of moved value
    println!(" > s1: error: borrow of moved value");
}

fn concrete_lifetimes_references() {
    println!("Concrete Lifetimes");
    let r1: &String;

    println!(" > outer: error: r1 declared but left uninitialized");
    {
        let s1 = String::from("Hello, Ferris!");
        r1 = &s1;
        println!(" > inner: r1: {r1}");
        println!(" > inner: error: s1 does not live long enough");
        // r1 = &s1; error: s1 does not live long enough
    }
    // println!(" > outer: r1: {r1}");
    println!(" > outer: error: r1 borrowed value does not live long enough");
}

fn concrete_lifetimes_non_lexical() {
    let n1 = r#"
    ---
    pod: Non-Lexical Lifetimes
    - Lifetimes that are not tied to scope
    - r1 and r2 do not live for the entire duration of the scope. So there is no conflict between mutable and immutable references 
    ---"#;
    println!("{n1}");

    println!("Non-Lexical Lifetimes");

    let mut s1 = String::from("Hello, Ferris");
    println!(" > mut s1: {s1}");

    let r1 = &s1;
    println!(" > &r1: {r1}");
    println!(" > &r1: lifetime ends here");

    let r2 = &mut s1;
    println!(" > &mut r2: {r2}");
    r2.push_str("!"); // lifetime of r2 ends here
    println!(" > push_str r2: {r2}");
    println!(" > &mut r2: lifetime ends here");

    println!(" > r1: error: Cannot borrow r2 as mutable (lifetimes overlap)");
    // println!("r1: {}", r1); error: Cannot borrow r2 as mutable (lifetimes overlap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_concrete_lifetimes() {
        concrete_lifetimes()
    }

    #[test]
    fn run_concrete_lifetimes_scope() {
        concrete_lifetimes_scope();
    }

    #[test]
    fn run_concrete_lifetimes_moving() {
        concrete_lifetimes_moving();
    }

    #[test]
    fn run_concrete_lifetimes_references() {
        concrete_lifetimes_references();
    }

    #[test]
    fn run_concrete_lifetimes_non_lexical() {
        concrete_lifetimes_non_lexical();
    }
}
