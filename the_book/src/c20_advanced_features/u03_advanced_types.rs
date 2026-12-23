//! # Advanced Types

use std::{fmt, io::Error};

fn types_alias() {
	let n1 = r#"
	---
	pod: NewType Pattern
	- Statically enforce that values are never confused at indicating the units of a value
	- Can expose a public API that is different from the API of the private inner type

	pod: Type Alias
	- To give an existing type another name
	- To reduce repetition such as function signature

	pod: Thunk
	- A word for code to be evaluated at a later time
	---"#;
	println!("{n1}");

	println!("Type Alias");
	type Kilometers = i32;
	let x: i32 = 5;
	let y: Kilometers = 10;
	println!(" > main");
	println!(" > Kilometers = 10");
	println!(" > x: i32 = {x}, y: Kilometers = {y}");

	println!(" > main");
	type Thunk = Box<dyn Fn() + Send + 'static>;
	println!(" > Thunk = Box<dyn Fn() + Send + 'static>;");

	let f1: Thunk = Box::new(|| println!("hi"));

	fn takes_long_type(f: Thunk) {
		println!(" > func: takes Thunk");
	}

	fn returns_long_type() -> Thunk {
		Box::new(|| println!(" > func: returns Thunk"))
	}
}

fn types_alias_result() {
	pub trait WriteV1 {
		fn write(&mut self, buf: &[u8]) -> Result<usize, Error>;
		fn flush(&mut self) -> Result<(), Error>;
		fn write_al(&mut self, buf: &[u8]) -> Result<(), Error>;
		fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<(), Error>;
	}

	type Resulto<T> = std::result::Result<T, std::io::Error>;

	pub trait WriteV2 {
		fn write(&mut self, buf: &[u8]) -> Resulto<usize>;
		fn flush(&mut self) -> Resulto<()>;
		fn write_al(&mut self, buf: &[u8]) -> Resulto<()>;
		fn write_fmt(&mut self, fmt: fmt::Arguments) -> Resulto<()>;
	}

	println!("Type Alias");
	println!(" > main: Resulto<T> = std::result::Result<T, std::io::Error>");
}

fn types_never() {
	let n1 = r#"
	---
	pod: The Never Type `!`
	- Known in type theory lingo as the `empty type` because it has no values
	- Stands in the place of the return type when a function will never return
	- The `continue` and `panic` keywords have a `!` value
	- Expressions of type `!` can be coerced into any other type
	- For a loop that never ends represents `!` is the value of the expression

	pod: Diverging Functions
	- Functions that return `never`
	- We can’t create values of the type `!` so those functions can never possibly return
	---"#;
	println!("{n1}");

	println!("The Never Type");
	println!(" > main: !: loop {{ println!(\"forever\") }}");
}

fn types_dynamically_sized() {
	let n1 = r#"
	---
	pod: Dynamically Sized Types
	- Sometimes referred to as DSTs or Unsized Types
	- Values whose size we can know only at runtime
	- We can’t create a variable of type `str`, nor can we take an argument of type `str`
	- They have an extra bit of metadata that stores the size of the dynamic information (as string slices)
	- We must always put values of dynamically sized types behind a pointer of some kind
	- Every trait is a dynamically sized type we can refer to by using the name of the trait
	- Rust provides the Sized trait to determine whether or not a type’s size is known at compile time

	pod: Memory Allocation
	- Rust needs to know how much memory to allocate for any value of a particular type
	- All values of a type must use the same amount of memory
	- It's not possible to create a variable holding a dynamically sized type
	- The `&T` is a single value that stores the memory address of where the T is located
	- A string slice is two values: the address (starting position) of the `str` and its length.
	- We can know the size of a string slice value at compile time: It’s twice the length of a usize
	---"#;
	println!("{n1}");

	println!("DST Dynamically Sized Types");
	fn generic<T: Sized>(t: &T) {}
	println!(" > main: T: Sized");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_types_alias() {
		types_alias();
	}

	#[test]
	fn run_types_alias_result() {
		types_alias_result();
	}

	#[test]
	fn run_types_never() {
		types_never();
	}

	#[test]
	fn run_types_dynamically_sized() {
		types_dynamically_sized();
	}
}
