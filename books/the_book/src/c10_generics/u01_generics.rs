//! # Generic Data Types

use std::cmp::PartialOrd;

fn largest_v1() {
	let numbers = vec![34, 50, 35, 100, 65, 80];
	println!(" > func: Vec<i32> numbers: {numbers:?}");

	let mut largest = &numbers[0];
	for number in &numbers {
		if number > largest {
			largest = number;
		}
	}
	println!(" > func: largest: {largest}");
}

fn largest_v2(numbers: &[i32]) {
	println!(" > func: &[i32] numbers: {numbers:?}");

	let mut largest = &numbers[0];
	for number in numbers {
		if number > largest {
			largest = number;
		}
	}
	println!(" > func: largest: {largest}");
}

fn largest_v3<T: PartialOrd>(list: &[T]) -> &T {
	println!(" > func: &[T] list");
	println!(" > func: T: PartialOrd");

	let mut largest: &T = &list[0];
	for item in list {
		if item > largest {
			largest = item;
		}
	}
	println!(" > largest: &T");
	largest
}

#[derive(Debug)]
struct PointV1<T> {
	x: T,
	y: T,
}

impl<T> PointV1<T> {
	fn x(&self) -> &T {
		println!(" > impl: x() x: T");
		&self.x
	}
}

impl PointV1<f32> {
	fn distance(&self) -> f32 {
		println!(" > impl: distance(), powi() integer power");
		(self.x.powi(2) + self.y.powi(2)).sqrt()
	}
}

#[derive(Debug)]
struct PointV2<X1, Y1> {
	x: X1,
	y: Y1,
}

impl<X1, Y1> PointV2<X1, Y1> {
	fn mix<X2, Y2>(self) -> () {
		println!(" > impl: mix() Generics: X2 and Y2 only relevant to method");
	}
}

fn generics_definition() {
	let n1 = r#"
	---
	pod: Generics
	- Abstract stand-ins for concrete types or other properties
	- Allow to replace specific types with a placeholder that represent multiple types
	- We can specify constraints on generic types when defining methods on the type
	- Other instances will not have this method defined
	- Some generics can be declared after 'impl' because they go with the struct definition
	- Other generics can be declared after a method name because they are only relevant to the method
	---"#;
	println!("{n1}");
}

fn generics_largest_v1() {
	println!("Generics");
	println!(" > main: largest v1");
	largest_v1();
}

fn generics_largest_v2() {
	println!("Generics");

	println!(" > main: largest v2");
	let n1 = vec![34, 50, 35, 100, 65, 80];
	largest_v2(&n1);

	println!(" > main: largest v2");
	let n2 = vec![102, 34, 6000, 89, 54, 2, 43, 8];
	largest_v2(&n2);
}

fn generics_in_functions() {
	let n1 = r#"
	---
	trait: `PartialOrd`
	- We want to compare values of type `T`. We can only use types whose values can be ordered
	- The standard library implementes this trait on both `i32` and `char`
	---"#;
	println!("{n1}");

	println!("Generics");

	println!(" > main: generic using numbers");
	let numbers: Vec<i32> = vec![34, 50, 25, 100, 65, 98];
	println!(" > main: numbers: {numbers:?}");
	let res1 = largest_v3(&numbers);
	println!(" > main: res1: {res1}");

	println!(" > main: generic using chars");
	let chars: Vec<char> = vec!['h', 'a', 'k', 'u'];
	println!(" > main: chars: {chars:?}");
	let res2 = largest_v3(&chars);
	println!(" > main: res2: {res2}");
}

fn generics_in_structs() {
	println!("Generics");

	let p1 = PointV1 { x: 5, y: 10 };
	println!(" > struct p1: {p1:?}");

	let p2 = PointV1 { x: 1.1, y: 4.3 };
	println!(" > struct p2: {p2:?}");

	let p3 = PointV2 { x: 6, y: 7.8 };
	println!(" > struct p3: {p3:?}");
}

fn generics_in_enums() {
	println!("Generics");
	let op1 = Some("Hello");
	println!(" > enum: op1: {op1:?}");
}

fn generics_in_methods() {
	println!("Generics");

	let p1 = PointV1 { x: 5, y: 10 };
	println!(" > main: p1: {p1:?}");
	let x = p1.x();
	println!(" > main: x: {x}");
}

fn generics_monomorphization() {
	let n1 = r#"
	---
	pod: Monomorphization
	- The process of turning generic code into specific code by filling in concrete types when compiled
	- We pay no runtime cost for using generics
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_generics_definition() {
		generics_definition();
	}

	#[test]
	fn run_generics_largest_v1() {
		generics_largest_v1();
	}

	#[test]
	fn run_generics_largest_v2() {
		generics_largest_v2();
	}

	#[test]
	fn run_generics_in_functions() {
		generics_in_functions();
	}

	#[test]
	fn run_generics_in_structs() {
		generics_in_structs();
	}

	#[test]
	fn run_generics_in_enums() {
		generics_in_enums();
	}

	#[test]
	fn run_generics_in_methods() {
		generics_in_methods();
	}

	#[test]
	fn run_generics_monomorphization() {
		generics_monomorphization();
	}
}
