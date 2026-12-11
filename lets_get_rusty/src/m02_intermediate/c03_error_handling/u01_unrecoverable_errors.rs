//! # Unrecoverable Errors

fn unrecoverable_errors_panic_macro() {
    let n1 = r#"
    ---
    macro: `panic!()`
    - Error state that is unrecoverable
    - The program shows an error message and exits abruptly

    pod: RUST_BACKTRACE Variable
    - For more verbose error trace we can set: `RUST_BACKTRACE=1` or `RUST_BACKTRACE=full`
    ---"#;
    println!("{n1}");

    println!("Unrecoverable Errors");
    panic!(" > something went wrong!");
}

fn unrecoverable_errors_bug() {
    println!("Unrecoverable Errors");
    let vec: Vec<&str> = vec!["one", "two", "three"];
    println!(" > vec: {vec:?}");

    println!(" > accessing vec[7]");
    println!(" > {}", vec[7]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn run_unrecoverable_errors_panic_macro() {
        unrecoverable_errors_panic_macro();
    }

    #[test]
    #[should_panic]
    fn run_unrecoverable_errors_bug() {
        unrecoverable_errors_bug();
    }
}
