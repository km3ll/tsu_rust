//! # Recoverable Errors with Result

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};

fn read_username_v1() -> Result<String, io::Error> {
	println!(" > func: match expression");

	let res1 = File::open("hello.txt");
	let mut file = match res1 {
		Ok(file) => file,
		Err(err) => return Err(err),
	};

	let mut username = String::new();
	match file.read_to_string(&mut username) {
		Ok(_) => Ok(username),
		Err(err) => Err(err),
	}
}

fn read_username_v2() -> Result<String, io::Error> {
	println!(" > func: separate `?` operators");

	let mut file: File = File::open("hello.txt")?;
	let mut username: String = String::new();
	file.read_to_string(&mut username)?;
	Ok(username)
}

fn read_username_v3() -> Result<String, io::Error> {
	println!(" > func: linked `?` operators");

	let mut username = String::new();
	File::open("hello.txt")?.read_to_string(&mut username)?;
	Ok(username)
}

fn read_username_v4() -> Result<String, io::Error> {
	println!(" > func: `fs` create read_to_string");
	fs::read_to_string("hello.txt")
}

fn read_last_character_v5(text: &str) -> Option<char> {
	println!(" > func: str lines, next");
	text.lines().next()?.chars().last()
}

fn recoverable_definition() {
	let n1 = r#"
	---
	pod: Result
	- Loaded into scope by the prelude
	- `unwrap` returns the value inside the Ok variant or calls the panic! macro upon the Err variant
	- `expect` lets choose the error message for the `panic!` macro
	- Most Rustaceans choose 'expect' rather than 'unwrap' and give more context about why the operation is expected to succeed

	pod: ErrorKind
	- This enum has variants representing kinds of errors that might result from an io operation
	---"#;
	println!("{n1}");

	println!("Recoverable Errors");
	let path = "hello.txt";
	match File::open(path) {
		Ok(file) => println!(" > file: {file:?}"),
		Err(err) => panic!(" > problem opening path: {path}, error: {err:?}"),
	}
}

fn recoverable_error_kind() {
	println!("Recoverable Error Kind");
	let path = "hello.txt";

	match File::open(path) {
		Ok(file) => println!(" > file: {file:?}"),
		Err(err) => match err.kind() {
			ErrorKind::NotFound => match File::create(path) {
				Ok(fc) => println!(" > file created: {fc:?}"),
				Err(err) => println!(" > error creating file: {err:?}"),
			},
			_ => panic!(" > problem opening path: {path}, error: {err:?}"),
		},
	}
}

fn recoverable_unwrap() {
	println!("Recoverable Errors");
	println!(" > unwrap error result");
	File::open("hello.txt").unwrap();
}

fn recoverable_expect() {
	println!("Recoverable Errors");
	println!(" > expect with custom message");

	let path = "hello.txt";
	File::open(path).expect(&format!("Recoverable: file not found: {path}"));
}

fn recoverable_propagating_v1() {
	let n1 = r#"
	---
	pod: Propagating Errors
	- Returning the error to the calling code instead of handling it
	---"#;
	println!("{n1}");

	println!("Propagating Errors");
	let res = read_username_v1();
	println!(" > main: res: {res:?}");
}

fn recoverable_propagating_v2() {
	let n1 = r#"
	---
	pod: Question Mark (?) Operator
	- Placed after a Result value
	- Upon an Ok, the value inside will be returned from this expression
	- Upon an Err, the err will be returned from the whole function, as if we had used the return keyword
	- Can be used in functions whose return type is compatible with the value the `?` is used on
	- Can be used with Result, Option or another type that implements `FromResidual`

	pod: Question Mark On An Error
    - It goes through the `from` function of the `From` trait
	- The error type is converted into the error defined in the return type of the function
	- Then only one error type represents all the ways a function might fail
	---"#;
	println!("{n1}");

	println!("Question Mark Operator");
	let res = read_username_v2();
	println!(" > main: res: {res:?}");
}

fn recoverable_propagating_v3() {
	println!("Question Mark Operator");
	let res = read_username_v3();
	println!(" > main: res: {res:?}");
}

fn recoverable_propagating_v4() {
	println!("Question Mark Operator");
	let res = read_username_v4();
	println!(" > main: res: {res:?}");
}

fn recoverable_option() {
	println!("Question Mark Operator");

	let s1 = "";
	let res1 = read_last_character_v5(s1);
	println!(" > s1: {s1:?}, res1: {res1:?}");

	let s2 = "Hello";
	let res2 = read_last_character_v5(&s2);
	println!(" > s2: {s2:?}, res2: {res2:?}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	#[should_panic]
	fn run_recoverable_definition() {
		recoverable_definition();
	}

	#[test]
	#[should_panic]
	fn run_recoverable_unwrap() {
		recoverable_unwrap();
	}

	#[test]
	#[should_panic]
	fn run_recoverable_expect() {
		recoverable_expect();
	}

	#[test]
	fn run_recoverable_propagating_v1() {
		recoverable_propagating_v1();
	}

	#[test]
	fn run_recoverable_propagating_v2() {
		recoverable_propagating_v2();
	}

	#[test]
	fn run_recoverable_propagating_v3() {
		recoverable_propagating_v3();
	}

	#[test]
	fn run_recoverable_propagating_v4() {
		recoverable_propagating_v4();
	}

	#[test]
	fn run_recoverable_option() {
		recoverable_option();
	}
}
