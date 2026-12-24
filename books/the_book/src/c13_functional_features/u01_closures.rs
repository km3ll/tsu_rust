//! # Closures

use std::thread;

#[derive(Debug)]
struct Rectangle {
	width: u32,
	height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ShirtColor {
	Blue,
	Red,
}

#[derive(Debug)]
struct Inventory {
	shirts: Vec<ShirtColor>,
}

impl Inventory {
	fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
		println!(" > impl: giveaway()");
		user_preference.unwrap_or_else(|| self.most_stocked())
	}

	fn most_stocked(&self) -> ShirtColor {
		println!(" > impl: most_stocked()");

		let mut num_blue = 0;
		let mut num_red = 0;

		for color in &self.shirts {
			match color {
				ShirtColor::Blue => num_blue += 1,
				ShirtColor::Red => num_red += 1,
			}
		}
		println!(" > num_blue: {num_blue}, num_red: {num_red}");

		if num_blue > num_red {
			ShirtColor::Blue
		} else {
			ShirtColor::Red
		}
	}
}

fn closures_inventory() {
	let n1 = r#"
	---
	pod: Closures
	- Anonymous functions you can save in a variable or pass as argument
	- Unlike functions, closures can capture values from the scope in which they're defined
	- If the closure has parameters they appear between the two vertical pipes
	- The closure captures an immutable reference to the 'self' inventory instance and passes it with the code
	- A variable can bind to a closure definition, and we can latter use the variable and parentheses
	---"#;
	println!("{n1}");

	println!("Closures");
	let store = Inventory {
		shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
	};
	println!(" > main: store: {store:?}");

	let up1 = Some(ShirtColor::Red);
	let g1 = store.giveaway(up1);
	println!(" > main: user preference up1: {up1:?}, g1: {g1:?}");

	let up2 = None;
	let g2 = store.giveaway(up2);
	println!(" > main: user preference up2: {up2:?}, g2 {g2:?}");
}

fn closures_explicit() {
	let n1 = r#"
	---
	pod: Closure Types
	- Type annotations are required in functions because the types are part of an explicit interface exposed to users
	- Closures aren't used in an exposed interface. They're stored in variables and used without naming them
	- Closures are typically short and relevant only within a narrow context
	- The first time we call a closure the compiler infers its types. Those types are then locked into the closure
	---"#;
	println!("{n1}");

	// Function
	println!("Closure Types");

	fn add_one_v1(x: u32) -> u32 {
		x + 1
	};
	let r1 = add_one_v1(10);
	println!(" > function: add_one_v1() r1: {r1}");

	// Closures
	let add_one_v2 = |x: u32| -> u32 { x + 1 };
	let add_one_v3 = |x| x + 1;

	let r2 = add_one_v2(10);
	println!(" > closure: add_one_v2() r2: {r2}");

	let r3 = add_one_v3(10);
	println!(" > closure: add_one_v3() r3: {r3}");

	let same_value = |x| x;
	let r4 = same_value(String::from("hello"));

	println!(" > closure: same_value() r4: {r4}");
}

fn closures_references_immutable() {
	let n1 = r#"
	---
	pod: Closure Capture
	- Closures capture values: borrowing immutably, borrowing mutably and taking ownership.
	---"#;
	println!("{n1}");

	println!("Closure Capture");
	let v1 = vec![1, 2, 3];
	println!(" > v1: {v1:?}");

	let only_borrows = || println!(" > clos: v1: {v1:?}");

	println!(" > before only_borrows(): v1: {v1:?}");
	only_borrows();

	println!(" > after only_borrows(): v1: {v1:?}");
}

fn closures_references_mutable() {
	println!("Closure Capture");
	let mut v2 = vec![5, 6, 7];
	println!(" > mut v2: {v2:?}");

	let mut borrows_mutably = || {
		v2.push(8);
		println!(" > clos: v2: {v2:?}");
	};

	println!(" > before borrows_mutably()");
	borrows_mutably();
	println!(" > after borrows_mutably() v2: {v2:?}");
}

fn closures_move_ownership() {
	let n1 = r#"
	---
	pod: Closures Moving Ownership
	- Use the `move` keyword before the parameter list
	- This technique is mostly used when passing a closure to a new thread to move the data
	---"#;
	println!("{n1}");

	println!("Closures Moving Ownership");
	let v3 = vec![5, 10, 15, 20];
	println!(" > v3: {v3:?}");

	thread::spawn(move || println!(" > clos: moved to thread: v3: {v3:?}"))
		.join()
		.unwrap();
}

fn closures_values_out() {
	let n1 = r#"
	---
	pod: Closure Body
	- can move a captured value out
	- can mutate a captured value
	- can neither move nor mutate a value
	- can capture nothing from the environment

	pod: Closure Fn Trait
	- The way a closure captures and handles values affect which traits the closure implements
	- Traits are how functions and struct specify what kinds of closures they can use
	- Closures that don't move captured values out of their body and don't mutate captured values
	- Closures that capture nothing from their environment

	trait: `FnOnce`
	- Closures that can be called once
	- A closure that moves captured values out of its body implements only FnOnce and none of the other 'Fn' traits

	trait: `FnMut`
	- Closures that don't move captured values out of their body but might mutate the captured values
	---"#;

	/*
	impl<T> Option<T> {
		pub fn unwrap_or_else<F>(self, f: F) -> T
		where F: FnOnce() -> T {
			match self {
				Some(t) => t,
				None => f(),
			}
		}
	}
	 */
	println!("{n1}");
}

fn closures_functions() {
	let n1 = r#"
	---
	pod: Functions Instead of Closures
	- We can use the name of a function if what we want doesn't require a value from the environment
	- On an `Option<Vec<T>>` we could call unwrap_or_else(Vec::new)
	- The compiler automatically implements whichever of the Fn traits is applicable
	---"#;
	println!("{n1}");
}

fn closures_valid_fn_mut() {
	let n1 = r#"
	---
	trait: `FnMut`
	- The closure doesn't capture, mutate, or move anything from its environment, so it can be called multiple times
	---"#;
	println!("{n1}");

	let mut l1 = [
		Rectangle {
			width: 10,
			height: 1,
		},
		Rectangle {
			width: 3,
			height: 5,
		},
		Rectangle {
			width: 5,
			height: 12,
		},
	];
	println!(" > main: l1: {l1:?}");

	l1.sort_by_key(|r| {
		println!(" > clos: sort_by_key()");
		r.width;
	});

	println!(" > main: l1: {l1:?}");
}

fn closures_invalid_fn_mut() {
	let mut l2 = [
		Rectangle {
			width: 10,
			height: 1,
		},
		Rectangle {
			width: 3,
			height: 5,
		},
		Rectangle {
			width: 5,
			height: 12,
		},
	];
	println!(" > main: mut l2: {l2:?}");

	let mut sort_operations: Vec<String> = vec![];
	let value = String::from(" > clos: called");
	let mut counter = 0;

	l2.sort_by_key(|r| {
		// cannot move out of `value`, a captured variable in an `FnMut` closure
		// sort_operations.push(value)
		counter += 1;
		r.width
	});

	println!(" > main: mut l2: {l2:?}, counter: {counter}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_closures_inventory() {
		closures_inventory();
	}

	#[test]
	fn run_closures_explicit() {
		closures_explicit();
	}

	#[test]
	fn run_closures_references_immutable() {
		closures_references_immutable();
	}

	#[test]
	fn run_closures_references_mutable() {
		closures_references_mutable();
	}

	#[test]
	fn run_closures_move_ownership() {
		closures_move_ownership();
	}

	#[test]
	fn run_closures_values_out() {
		closures_values_out()
	}

	#[test]
	fn run_closures_functions() {
		closures_functions()
	}

	#[test]
	fn run_closures_valid_fn_mut() {
		closures_valid_fn_mut()
	}

	#[test]
	fn run_closures_invalid_fn_mut() {
		closures_invalid_fn_mut()
	}
}
