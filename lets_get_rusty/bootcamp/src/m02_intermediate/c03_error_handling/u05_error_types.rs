//! # Multiple Error Types

use std::{error, fs, io, num::ParseIntError};

fn parse_file_v1(filename: &str) -> Result<i32, io::Error> {
    println!(" > func: parse_file()");

    let s = fs::read_to_string(filename)?;
    // error: couldn't convert the error to io::Error
    // let i = s.parse()?;
    let i = 20;
    Ok(i)
}

fn parse_file_v2(filename: &str) -> Result<i32, Box<dyn error::Error>> {
    println!(" > func: parse_file()");
    println!(" > func: read_to_string()?");
    let s = fs::read_to_string(filename)?;
    // let i = s.parse()?;
    let i = 20;
    Ok(i)
}

#[derive(Debug)]
enum ParseFileError {
    File,
    Parse(ParseIntError),
}

fn parse_file_v3(filename: &str) -> Result<i32, ParseFileError> {
    println!(" > func: parse_file()");
    println!(" > func: map_err()?");
    let s = fs::read_to_string(filename).map_err(|e| ParseFileError::File)?;
    let i = s.parse().map_err(|e| ParseFileError::Parse(e))?;
    Ok(i)
}

fn error_types() {
    let n1 = r#"
    ---
    pod: Error Types with Trait
    - Any type that implements the Error trait
    - The `?` operator converts concrete errors into trait object
    - Callers won't know what concrete errors are being returned
    - Used when callers don't care about specific errors

    method: `map_err()`
    - Maps a Result<T, E> to Result<T, F> by applying a function to a contained Err value, leaving an Ok value untouched
    - Can be used to pass through a successful result while handling an error
    ---"#;
    println!("{n1}");
}

fn multiple_error_types_error_enum() {
    println!("Multiple Error Types");

    let path = "example.txt";
    println!(" > main: path: {path}");

    let res1: Result<i32, ParseFileError> = parse_file_v3(path);
    println!(" > main: res1: {res1:?}");

    match res1 {
        Ok(i) => println!(" > main: i: {i}"),
        Err(e) => match e {
            ParseFileError::File => {
                println!(" > main: error: File")
            }
            ParseFileError::Parse(e) => {
                println!(" > main: error: {e}")
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_error_types() {
        error_types()
    }

    #[test]
    fn run_multiple_error_types_error_enum() {
        multiple_error_types_error_enum();
    }
}
