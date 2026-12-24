//! # Advanced Traits

use rand::Rng;
use std::fmt;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Add;

fn traits_associated_types() {
	pub trait Iterator {
		type Item;

		fn next(&mut self) -> Option<Self::Item>;
	}

	#[derive(Debug)]
	struct Counter {}

	impl std::iter::Iterator for Counter {
		type Item = i32;

		fn next(&mut self) -> Option<Self::Item> {
			Some(rand::thread_rng().gen_range(1..=100))
		}
	}

	let n1 = r#"
	---
	pod: Associated Types
	- Connect a type placeholder with a trait
	- Trait method definitions use these placeholder types in their signatures
	- The implementor of a trait specifies the concrete type to be used
	- We can’t implement a trait on a type multiple times
	---"#;
	println!("{n1}");

	println!("Associated Types");
	let mut c1 = Counter {};
	println!(" > c1: {c1:?}, next(): {:?}", c1.next());
}

fn traits_default_generic() {
	let n1 = r#"
	---
	pod: Generic Type Parameters
	- We can specify a default concrete type for the generic type
	- Useful with Operator Overloading: customizing the behavior of an operator (such as `+`)

	pod: Default Type Parameter Syntax
	- The `Rhs` generic type parameter is short for "Right-Hand Side" as in `trait Add<Rhs=Self`>
	---"#;
	println!("{n1}");

	#[derive(Clone, Copy, Debug, PartialEq)]
	struct Point {
		x: i32,
		y: i32,
	}

	impl Add for Point {
		type Output = Point;

		fn add(self, other: Point) -> Point {
			println!(" > func: add operator: `+`");
			Point {
				x: self.x + other.x,
				y: self.y + other.y,
			}
		}
	}

	println!("Operator Overloading");

	let p1 = Point { x: 1, y: 0 };
	println!(" > main: p1: {p1:?}");

	let p2 = Point { x: 2, y: 3 };
	println!(" > main: p2: {p2:?}");

	let p3 = p1 + p2;
	println!(" > main: p3: {p3:?}");
}

fn traits_new_type_pattern() {
	let n1 = r#"
	---
	pod: Newtype Pattern
	- A thin wrapping of an existing type in another struct
	---"#;
	println!("{n1}");

	#[derive(Debug)]
	struct Millimeters {
		val: u32,
	};

	#[derive(Debug)]
	struct Meters {
		val: u32,
	}

	impl Add<Meters> for Millimeters {
		type Output = Millimeters;
		fn add(self, other: Meters) -> Millimeters {
			println!(" > func: add operator: `+`");
			Millimeters {
				val: self.val + (other.val * 1_000),
			}
		}
	}

	println!("New Type Pattern");
	let meters = Meters { val: 1 };
	println!(" > main: meters: {meters:?}");

	let millis1 = Millimeters { val: 300 };
	println!(" > main: millis1: {millis1:?}");

	let millis2 = millis1 + meters;
	println!(" > main: millis2: {millis2:?}");
}

fn traits_identically_named_methods() {
	let n1 = r#"
	---
	pod: Identically Named Methods
	- Nothing prevents a trait from having a method with the same name as another trait's method
	- We need to specify the trait name before the method name
	---"#;
	println!("{n1}");

	trait Pilot {
		fn fly(&self);
	}

	trait Wizard {
		fn fly(&self);
	}

	#[derive(Debug)]
	struct Human {
		name: String,
	}

	impl Pilot for Human {
		fn fly(&self) {
			println!(" > pilot: this is your captain speaking.");
		}
	}

	impl Wizard for Human {
		fn fly(&self) {
			println!(" > wizard: Up!");
		}
	}

	impl Human {
		fn fly(&self) {
			println!(" > human: *waving arms furiously*");
		}
	}

	println!("Identically Named Methods");

	let human = Human {
		name: String::from("John"),
	};
	println!(" > main: {human:?}");

	Pilot::fly(&human);
	Wizard::fly(&human);
	human.fly();
}

fn traits_identically_named_functions() {
	let n1 = r#"
	---
	pod: Identically Named Functions
	- Associated functions that are not methods don't have a self parameter
	- We need to use fully qualified syntax
	---"#;
	println!("{n1}");

	#[derive(Debug)]
	struct Dog {}

	impl Dog {
		fn baby_name() -> String {
			String::from("Spot")
		}
	}

	trait Animal {
		fn baby_name() -> String;
	}

	impl Animal for Dog {
		fn baby_name() -> String {
			String::from("Puppy")
		}
	}

	println!("Identically Named Functions");
	println!(" > main: Dog::baby_name(): {}", Dog::baby_name());
	println!(
		" > main: Animal::baby_name(): {}",
		<Dog as Animal>::baby_name()
	);
}

#[derive(Debug)]
struct Point {
	x: u32,
	y: u32,
}

impl Display for Point {
	fn fmt(&self, f: &mut Formatter) -> fmt::Result {
		println!(" > impl: fmt()");
		write!(f, "({}, {})", self.x, self.y)
	}
}

trait OutlinePrint: fmt::Display {
	fn outline_print(&self) {
		let output = self.to_string();
		let len = output.len();

		println!("{}", "*".repeat(len + 4));
		println!("*{}*", " ".repeat(len + 2));
		println!("* {output} *");
		println!("*{}*", " ".repeat(len + 2));
		println!("{}", "*".repeat(len + 4));
	}
}

impl OutlinePrint for Point {}

fn traits_super_trait() {
	let n1 = r#"
	---
	pod: Super Trait
	- A trait definition that depends on another trait
	- For a type to implement the first trait, you want to require that type to also implement the second trait
	---"#;
	println!("{n1}");

	println!("Super Trait");

	let p1: Point = Point { x: 1, y: 3 };
	println!(" > main p1: {p1:?}");
	p1.outline_print();
}

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "[{}]", self.0.join(", "))
	}
}

fn traits_new_type_wrapper() {
	let n1 = r#"
	---
	pod: Newtype Pattern
	- To get around the orphan rule restriction, which involves creating a new type in a tuple struct
	- The tuple struct will have one field and be a thin wrapper around the type for which we want to implement a trait

	pod: Orphan Rule
	- We’re only allowed to implement a trait on a type if either the trait or the type, or both, are local to our crate
	---"#;
	println!("{n1}");

	println!("Newtype Pattern");
	let wp1 = Wrapper(vec![String::from("hello"), String::from("world")]);
	println!(" > main wp1: {wp1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_traits_associated_types() {
		traits_associated_types();
	}

	#[test]
	fn run_traits_default_generic() {
		traits_default_generic();
	}

	#[test]
	fn run_traits_new_type_pattern() {
		traits_new_type_pattern();
	}

	#[test]
	fn run_traits_identically_named_methods() {
		traits_identically_named_methods();
	}

	#[test]
	fn run_traits_identically_named_functions() {
		traits_identically_named_functions();
	}

	#[test]
	fn run_traits_super_trait() {
		traits_super_trait();
	}

	#[test]
	fn run_traits_new_type_wrapper() {
		traits_new_type_wrapper();
	}
}
