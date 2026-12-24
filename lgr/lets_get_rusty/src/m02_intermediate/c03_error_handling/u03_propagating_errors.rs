//! # Propagating Errors

use std::{
    fs::File,
    io::{self, Read},
};

#[derive(Debug)]
struct User {
    first_name: String,
    last_name: String,
}

fn get_initials(user: User) -> Option<String> {
    println!(" > func: get_initials()");

    let first_initial = user.first_name.chars().next()?;
    let last_initial = user.last_name.chars().next()?;
    println!(" > func: .next()?");

    Some(format!("{first_initial}.{last_initial}."))
}

fn read_file_v1(name: &str) -> Result<String, io::Error> {
    println!(" > func: read_file()");

    let mut file: File = File::open(name)?;
    println!(" > func: open()?");

    // pod: Empty heap-allocated String
    let mut contents: String = String::new();
    file.read_to_string(&mut contents)?;
    println!(" > func: read_to_string()?");

    Ok(contents)
}

fn read_file_v2(name: &str) -> Result<String, io::Error> {
    println!(" > func: read_file()");

    // pod: in-line error propagation
    let mut contents: String = String::new();
    File::open(name)?.read_to_string(&mut contents)?;
    println!(" > func: open()?.read_to_string()?");

    Ok(contents)
}

fn propagating_errors_question_mark_v1() {
    let n1 = r#"
    ---
    pod: Question Mark Operator (`?`)
    - Unwraps valid values or returns erroneous values propagating them to the calling function
    - Also works with Optional type
    ---"#;
    println!("{n1}");

    println!("Propagating Errors");

    let path = "example.txt";
    println!(" > main: path: {path}");

    let r1 = read_file_v1(path);
    println!(" > main: r1: {r1:?}")
}

fn propagating_errors_question_mark_v2() {
    println!("Propagating Errors");

    let path = "example.txt";
    println!(" > main: path: {path}");

    let r2 = read_file_v2(path);
    println!(" > main: r2: {r2:?}")
}

fn propagating_errors_option() {
    println!("Propagating Errors Option");

    let u1 = User {
        first_name: String::from("John"),
        last_name: String::from("Wick"),
    };
    println!(" > main: u1: {u1:?}");

    let res1 = get_initials(u1);
    println!(" > main: res1: {res1:?}");

    let u2 = User {
        first_name: String::from("John"),
        last_name: String::from(""),
    };
    println!(" > main: u2: {u2:?}");

    let res2 = get_initials(u2);
    println!(" > main: res2: {res2:?}");

    let u3 = User {
        first_name: String::from(""),
        last_name: String::from("Wick"),
    };
    println!(" > main: u3: {u3:?}");

    let res3 = get_initials(u3);
    println!(" > main: res3: {res3:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_propagating_errors_question_mark_v1() {
        propagating_errors_question_mark_v1();
    }

    #[test]
    fn run_propagating_errors_question_mark_v2() {
        propagating_errors_question_mark_v2();
    }

    #[test]
    fn run_propagating_errors_option() {
        propagating_errors_option();
    }
}
