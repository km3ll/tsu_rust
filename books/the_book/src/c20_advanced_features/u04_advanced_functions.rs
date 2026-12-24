//! # Advanced Functions and Closures

fn add_one(x: i32) -> i32 {
	println!(" > func: add_one x: {x}");
	x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
	println!(" > func: do_twice arg: {arg}");
	f(arg) + f(arg)
}

fn functions_pointers() {
	let n1 = r#"
	---
	pod: Function Pointers
	- To pass a function already defined, using the `fn` type
	- Implement all three of the closure traits (Fn, FnMut, and FnOnce)
	- It’s best to write functions using a generic type and one of the closure traits so that your functions can accept either functions or closures.
	---"#;
	println!("{n1}");

	println!("Function Pointers");
	let x = 5;
	println!(" > main: x: {x}");

	let res = do_twice(add_one, x);
	println!(" > main: res: {res}");
}

fn functions_closures() {
	let numbers: Vec<i32> = vec![1, 2, 3];

	println!("Closure to_string");
	println!(" > numbers: {numbers:?}");

	let str1: Vec<String> = numbers.iter().map(|i| i.to_string()).collect();
	println!(" > str1: {str1:?}");

	println!("Function to_string");
	println!(" > numbers: {numbers:?}");

	let str2: Vec<String> = numbers.iter().map(ToString::to_string).collect();
	println!(" > str2: {str2:?}");
}

#[derive(Debug)]
enum Status {
	Value(u32),
	Stop,
}

fn functions_enums() {
	println!("Enums");
	let values: Vec<Status> = (1u32..=3).map(Status::Value).collect();
	println!(" > values: {values:?}");
}

fn returns_closure_beta() -> impl Fn(i32) -> i32 {
	|x| {
		println!(" > closure: x: {x}");
		x + 1
	}
}

fn returns_closure() -> Box<dyn Fn(i32) -> i32> {
	Box::new(|x| {
		println!(" > box: closure: x: {x}");
		x + 1
	})
}

fn returns_initialized_closure(init: i32) -> Box<dyn Fn(i32) -> i32> {
	Box::new(move |x| {
		println!(" > box: closure: init: {init}");
		x + init
	})
}

fn functions_returning_closures() {
	let n1 = r#"
	---
	pod: Returning Closures
	- Closures are represented by traits, which means you can't return closures directly
	- You can return any function type using the `impl Trait` syntax

	pod: Opaque Type
	- Created whenever we return an impl Trait
	- A type where we cannot see into the details of what Rust constructs for us
	- Even functions returning closures that implement the same trait, Fn(i32) -> i32, generate distinct opaque types
	- We can use a trait object instead: Box<dyn Fn(i32) -> i32>
	---"#;
	println!("{n1}");

	println!("Opaque Types");
	let init = 123;
	println!(" > main: init: 123");

	let handlers: Vec<Box<dyn Fn(i32) -> i32>> =
		vec![returns_closure(), returns_initialized_closure(init)];

	let x = 5;
	println!(" > main: x: {x}");
	for handler in handlers {
		let output = handler(x);
		println!(" > main: output: {output}");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_functions_pointers() {
		functions_pointers();
	}

	#[test]
	fn run_functions_closures() {
		functions_closures();
	}

	#[test]
	fn run_functions_enums() {
		functions_enums();
	}

	#[test]
	fn run_functions_returning_closures() {
		functions_returning_closures();
	}
}
