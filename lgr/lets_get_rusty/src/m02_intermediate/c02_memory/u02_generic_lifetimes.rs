//! # Generic Lifetimes

fn generic_lifetimes() {
    let n1 = r#"
    ---
    pod: Borrow Checker
    - Knows that the lifetime of result is still valid

    pod: Lifetime Specifiers
    - A.k.a. generic lifetime annotations
    - A way to describe the relationship between lifetimes of references
    - Created with an apostrophe or tick (`'`)
    - The convention is to define it as lowercase starting with `'a`

    pod: Relationship Between Lifetimes
    - The lifetime of the return value is equal to the shortest lifetime passed in

    pod: Lifetimes of Return Values
    - The lifetime of a return value must be tied to the lifetime of the input parameters

    pod: Static Lifetime
    - A lifetime that lasts for the entire duration of the program
    - One example are string slices
    - They live in the program's binary
    - The lifetime must be at least as long as p1 or p2
    ---"#;
    println!("{n1}");
}

fn start_game_v1() {
    let p1 = String::from("Player 1");
    let p2 = String::from("Player 2");

    println!(" > main: p1.as_str(): {p1}");
    let turn = first_turn_two_lifetimes(p1.as_str(), p2.as_str());

    println!(" > main: player going first is: {}", turn);
} // Lifetime of p1 and p2 ends here

fn start_game_v2() {
    let p1 = String::from("Player 1");
    println!(" > outer: p1.as_str(): {p1}");
    {
        let p2 = String::from("Player 2");
        println!(" > inner: p2.as_str(): {p2}");

        let turn = first_turn_two_lifetimes(p1.as_str(), p2.as_str());
        println!(" > inner: player going first is: {}", turn);
    }
}

fn start_game_v3() {
    let p1 = String::from("Player 1");
    println!(" > outer: p1: {p1}");
    let turn: &str;
    {
        let p2 = String::from("Player 2");
        println!(" > inner: p2: {p2}");
        turn = first_turn_one_lifetime(p1.as_str(), p2.as_str());
    }
    println!(" > outer: player going first is: {}", turn);
}

fn start_game_v4() {
    let p1 = String::from("Player 1");
    println!(" > outer: p1: {p1}");
    let r1: &str;
    let r2: &str;
    {
        let p2 = String::from("Player 2");
        println!(" > inner: p2: {p2}");

        r1 = first_turn_static_lifetime_v1(p1.as_str(), p2.as_str());
        println!(" > inner: r1: {r1}");

        r2 = first_turn_static_lifetime_v2(p1.as_str(), p2.as_str());
        println!(" > inner: r2: {r2}");
    }
    println!(" > outer: player going first is: {}", r1);
    println!(" > outer: player going first is: {}", r2);
}

// error: missing lifetime specifier
// fn first_turn(p1: &str, p2: &str) -> &str {

fn first_turn_two_lifetimes<'a>(p1: &'a str, p2: &'a str) -> &'a str {
    println!(" > func: lifetime 'a");
    if rand::random() { p1 } else { p2 }
}

fn first_turn_one_lifetime<'a>(p1: &'a str, p2: &str) -> &'a str {
    println!(" > func: first lifetime 'a");
    p1
}

fn first_turn_static_lifetime_v1<'a>(p1: &'a str, p2: &str) -> &'a str {
    let s: &'static str = "Hello, Ferris!";
    println!(" > func: static lifetime &'static s: {s}");
    s
}

fn first_turn_static_lifetime_v2(p1: &str, p2: &str) -> &'static str {
    let s: &'static str = "Hello, Ferris!";
    s
}

fn generic_lifetimes_same_lifetimes() {
    println!("Same Lifetimes");
    start_game_v1();
}

fn generic_lifetimes_different_lifetimes() {
    println!("Different Lifetimes");
    start_game_v2();
}

fn generic_lifetimes_one_lifetime() {
    println!("One Lifetime");
    start_game_v3();
}

fn generic_lifetimes_static_lifetime() {
    println!("Static Lifetime");
    start_game_v4();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_generic_lifetimes() {
        generic_lifetimes()
    }

    #[test]
    fn run_generic_lifetimes_same_lifetimes() {
        generic_lifetimes_same_lifetimes();
    }

    #[test]
    fn run_generic_lifetimes_different_lifetimes() {
        generic_lifetimes_different_lifetimes();
    }

    #[test]
    fn run_generic_lifetimes_static_lifetime() {
        generic_lifetimes_static_lifetime();
    }
}
