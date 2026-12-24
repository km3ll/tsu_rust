//! # Recoverable Errors

use std::{fs::File, io::Read};

fn get_user(id: String) -> Result<u32, String> {
    println!(" > func: get_user()");
    if id.is_empty() {
        Err(String::from("ID cannot be empty"))
    } else {
        Ok(1)
    }
}

fn recoverable_errors_basic() {
    let n1 = r#"
    ---
    enum: `Result`
    - Variants: Ok(T), Err(E)
    - Methods: unwrap(), expect(msg)
    ---"#;
    println!("{n1}");

    println!("Recoverable Errors");

    let r1: Result<u32, String> = get_user(String::from(""));
    println!(" > main: r1: {r1:?}");

    let r2: Result<u32, String> = get_user(String::from("1100"));
    println!(" > main: r2: {r2:?}");
}

fn recoverable_errors_file() {
    println!("Recoverable Errors");
    let path = "example.txt";
    let r1: Result<File, std::io::Error> = File::open(path);
    println!(" > path: {path:?}, r1: {r1:?}");
}

fn recoverable_errors_match() {
    println!("Match of Recoverable Errors");
    let r1: Result<File, std::io::Error> = File::open("example.txt");
    let file = match r1 {
        Ok(file) => {
            println!(" > ok");
            file
        }
        Err(error) => {
            println!(" > error: {error:?}");
            panic!("Failed to open file: {:?}", error);
        }
    };
}

fn recoverable_errors_unwrap() {
    println!("Unwrap Recoverable Errors");

    let path = "example.txt";
    println!(" > path: {path:?}");

    let file: File = File::open(path).unwrap();
}

fn recoverable_errors_expect() {
    println!("Expect Recoverable Errors");

    let path = "example.txt";
    println!(" > path: {path:?}");

    let file: File = File::open(path).expect("Failed to open file.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_recoverable_errors_basic() {
        recoverable_errors_basic();
    }

    #[test]
    fn run_recoverable_errors_file() {
        recoverable_errors_file();
    }

    #[test]
    #[should_panic]
    fn run_recoverable_errors_match() {
        recoverable_errors_match();
    }

    #[test]
    #[should_panic]
    fn run_recoverable_errors_unwrap() {
        recoverable_errors_unwrap();
    }

    #[test]
    #[should_panic]
    fn run_recoverable_errors_expect() {
        recoverable_errors_expect();
    }
}
