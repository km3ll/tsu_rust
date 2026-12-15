//! # Characteristics of Object-Oriented Languages

#[derive(Debug)]
struct Collection {
	list: Vec<i32>,
	average: f64,
}

impl Collection {
	pub fn new() -> Self {
		Collection {
			list: vec![],
			average: 0.0,
		}
	}

	pub fn add(&mut self, value: i32) {
		println!(" > impl: add()");
		self.list.push(value);
		self.update_average();
	}

	pub fn remove(&mut self) -> Option<i32> {
		println!(" > impl: remove()");
		self.list.pop().map(|value| {
			self.update_average();
			value
		})
	}

	pub fn average(&self) -> f64 {
		println!(" > impl: average()");
		self.average
	}

	fn update_average(&mut self) {
		println!(" > impl: update_average()");
		let total: i32 = self.list.iter().sum();
		self.average = total as f64 / self.list.len() as f64;
	}
}

fn oop_definitions() {
	let n1 = r#"
	---
	pod: Object-Oriented Programming
	- Alan Kay coined this term in 1967

	pod: Objects
	- An object packages both data and the procedures that operate on that data
	- The procedures are typically called methods or operations

	pod: Encapsulation
	- The implementation details of an object aren’t accessible to code using that object
	- The only way to interact with an object is through its public API
	- Code using the object shouldn’t be able to reach into the object’s internals and change data or behavior directly

	pod: Inheritance
	- A mechanism whereby an object can inherit elements from another object’s definition
	- Gaining a parent object’s data and behavior without you having to define them again

	pod: Polymorphism
	- You can substitute multiple objects for each other at runtime if they share certain characteristics

	pod: Bounded Parametric Polymorphism
	- Rust uses generics to abstract over different possible types and trait bounds to impose constraints on what those types must provide
	---"#;
	println!("{n1}");
}

fn oop_encapsulation() {
	println!("Encapsulation");
	let mut col1 = Collection::new();
	println!(" > main: col1: {col1:?}");

	col1.add(10);
	col1.add(20);
	col1.add(60);

	println!(" > main: average: {}", col1.average());

	col1.remove();
	println!(" > main: average: {}", col1.average());
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_oop_definitions() {
		oop_definitions();
	}

	#[test]
	fn run_oop_encapsulation() {
		oop_encapsulation();
	}
}
