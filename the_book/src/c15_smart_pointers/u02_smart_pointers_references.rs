//! # Treating Smart Pointers Like Regular References

use std::ops::Deref;

#[derive(Debug)]
struct MyBox<T>(T);

impl<T> MyBox<T> {
	fn new(x: T) -> MyBox<T> {
		println!(" > impl: new()");
		MyBox(x)
	}
}

impl<T> Deref for MyBox<T> {
	type Target = T;

	fn deref(&self) -> &Self::Target {
		println!(" > impl: deref()");
		&self.0
	}
}

fn greet(name: &str) {
	println!(" > func: greet()");
	println!(" > hello, {name}!");
}

fn dereference() {
	let n1 = r#"
	---
	trait: `Deref`
	- Allows to customize the behavior of the 'dereference operator' `*`
	- A pointer is like an arrow to a value stored somewhere else
	- A number and a reference to a number are different types

	pod: Deref Coercion
	- Converts a reference to a type that implements the Deref trait into a reference for another type
	- It happens automatically on arguments to functions or methods
	- Allows to write code that works for either references or smart pointers
	- Rust uses deref as many times as necessary to get a reference to match a parameter's type
	- Is resolved at compile time, so there is no runtime penalty

	pod: Deref Coercion Cases
	- From &T to &U when T: Deref<Target=U>
	- From &mut T to & mut U when T: DerefMut<Target=U>
	- From &mut T to &U when T: Deref<Target=U>
	---"#;
	println!("{n1}");

	println!("Deref Coercion");
	let x: i32 = 5;
	let y: &i32 = &x;
	println!(" > y: {y} -> x: {x}");
}

fn dereference_box() {
	let n1 = r#"
	---
	pod: Box<T> Like Reference
	- Using a Box pointing to a copied value of x
	---"#;
	println!("{n1}");

	println!("Box<T> Reference");
	let x: i32 = 5;
	let y: Box<i32> = Box::new(x);

	println!(" > Box<y> -> x: {y:?}");
	assert_eq!(5, *y)
}

fn dereference_my_box() {
	let n1 = r#"
	---
	pod: Custom MyBox
	- To enable dereferencing we implement the Deref trait
	- We don't want to take ownership of the inner value inside MyBox<T>
	- `*y = *(y.deref())`
	---"#;
	println!("{n1}");

	let x = 5;
	let y: MyBox<i32> = MyBox::new(x);

	println!(" > MyBox<y> -> x: {y:?}");
	assert_eq!(5, *y);
	assert_eq!(5, *(y.deref()));
}

fn dereference_deref_coercion() {
	println!("Deref Coercion");

	let n1: MyBox<&str> = MyBox::new("World");
	println!(" > main: n1: {n1:?}");
	greet(&n1);

	let n2: String = String::from("Pod");
	println!(" > main: n2: {n2:?}");
	greet(&n2);

	let n3: &str = "Ferris";
	println!(" > main: n3: {n3:?}");
	greet(n3);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_dereference() {
		dereference();
	}

	#[test]
	fn run_dereference_box() {
		dereference_box()
	}

	#[test]
	fn run_dereference_my_box() {
		dereference_my_box()
	}

	#[test]
	fn run_dereference_deref_coercion() {
		dereference_deref_coercion()
	}
}
