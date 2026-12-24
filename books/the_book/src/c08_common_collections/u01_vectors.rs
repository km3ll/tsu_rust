//! # Storing Lists of Values with Vectors

#[derive(Debug)]
enum Cell {
	Int(i32),
	Float(f64),
	Text(String),
}

fn vectors_collections() {
	let n1 = r#"
	---
	pod: Collections
	- Vector: a variable number of values next to each other
	- String: a collection of characters
	- HashMap: associates a value with a specific key
	---"#;
	println!("{n1}");
}

fn vectors_definition() {
	let n1 = r#"
	---
	pod: Vectors
	- Store more than one value next to each other in memory
	- Store values of the same type
	- Reads via indexing or by using the 'get' method
	- Indexed by number, starting at zero
	- Indexing method panics when referencing a nonexistent element

	macro: `vec!()`
	- Creates a vector that holds the values you give it
	---"#;
	println!("{n1}");

	println!("Vectors");
	let vec1: Vec<i32> = Vec::new();
	println!(" > vec1: {vec1:?}");

	let vec2: Vec<i32> = vec![1, 2, 3];
	println!(" > vec2: {vec2:?}");
}

fn vectors_update() {
	println!("Vectors");
	let mut vec1: Vec<i32> = Vec::new();
	vec1.push(5);
	vec1.push(6);
	vec1.push(7);

	println!(" > mut vec1: {vec1:?}");
}

fn vectors_read() {
	let n1 = r#"
	---
	pod: Vector Ownership and Borrowing Rules
	- Vectors put the values next to each other in memory
	- Adding elements might require allocating new memory and copying the old elements into new space
	- In that case, references to elements would be pointing to deallocated memory
	- Dropping a vector drops its elements
	---"#;
	println!("{n1}");

	println!("Vectors");
	let vec1 = vec![1, 2, 3, 4, 5];
	println!(" > vec1: {vec1:?}");

	let e3: &i32 = &vec1[2];
	println!(" > element [2]: {e3}");

	let res: Option<&i32> = vec1.get(2);
	println!(" > get(2) res: {res:?}");

	match res {
		Some(e2) => println!(" > element e2: {e2}"),
		None => println!(" > no e2 found"),
	}
}

fn vectors_iterating() {
	println!("Vectors");
	let vec1 = vec![20, 40, 60];
	println!(" > vec1: {vec1:?}");

	for e in &vec1 {
		println!(" > e: {e}");
	}

	let mut vec2 = vec![10, 20, 25];
	println!(" > mut vec2: {vec2:?}");
	for i in &mut vec2 {
		*i += 50;
		println!(" > i =+ 50: {i}");
	}
	println!(" > mut vec2: {vec2:?}");
}

fn vectors_enums() {
	println!("Vectors");
	let vec1 = vec![
		Cell::Int(3),
		Cell::Float(4.5),
		Cell::Text(String::from("blue")),
	];
	println!(" > enum vec1: {vec1:?}");
}

fn vectors_dropping() {
	println!("Vectors");

	let mut vec1 = vec![1, 2, 3, 4];
	println!(" > mut vec1: {vec1:?}");

	let e1 = vec1.pop();
	println!(" > pop() e1: {e1:?}");

	println!(" > mut vec1: {vec1:?}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_vectors_collections() {
		vectors_collections();
	}

	#[test]
	fn run_vectors_definition() {
		vectors_definition();
	}

	#[test]
	fn run_vectors_update() {
		vectors_update();
	}

	#[test]
	fn run_vectors_read() {
		vectors_read();
	}

	#[test]
	fn run_vectors_iterating() {
		vectors_iterating();
	}

	#[test]
	fn run_vectors_enums() {
		vectors_enums();
	}

	#[test]
	fn run_vectors_dropping() {
		vectors_dropping();
	}
}
