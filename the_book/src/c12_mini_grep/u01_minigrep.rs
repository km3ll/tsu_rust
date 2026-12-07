//! # Command Line Program
//!
//! - Accepting Command Line Arguments
//! - Reading a File
//! - Refactoring to Improve Modularity and Error Handling
//! - Adding Functionality with Test Driven Development (TDD)
//! - Working with Environment Variables
//! - Redirecting Errors to Standard Error

fn mini_grep_definition() {
	let n1 = r#"
	---
	pod: Grep Program
	- [G]lobally search a [R]egular [E]xpression and [P]rint
	- Two hyphens in `cargo run --` to indicate the following arguments are for our program

	pod: Grep Arguments
	- The first value in the vector is the name of our binary

	pod: Grep Problems
	- 1. The main function has multiple resposabilities
	- 2. Configuration variables are not grouped together
	- 3. Error message does not share detailed information
	- 4. Error-handling code is defined in multiple places

	pod: Grep Errors
	- A call to panic!() is more appropriate for a programming problem than a usage problem
	- Many programmers expect 'new' functions to never fail
	- A non-Zero exit status is a convention to signal to the process that called our program that the program exited with an error state
	- Programs panic by calling `.expect()` method

	macro: `unimplemented!()`
	- Indicates unimplemented code by panicking with a message of "not implemented"

	pod: Multi-Line String
	- The backslash after the openning double quote tells Rust not to put a new line character at the beginning of the contents of this string literal

	pod: Vector Lifetimes
	- The data referenced by a slice needs to be valid for the reference to be valid
	- 'content' is the only parameter that should be connected to the return value using lifetime syntax

	method: `to_lowercase()`
	- Calling it creates new data rather than referencing existing data

	pod: Standard Outputs In Terminal
	- Standard output: for general information
	- Standard error: for error messages
	- This distinction enables users to choose to direct the successful output to a file but still print error messages to the screen

	macro: `eprintln!()`
	- Prints to the standard error with a new line
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_mini_grep_definition() {
		mini_grep_definition();
	}
}
