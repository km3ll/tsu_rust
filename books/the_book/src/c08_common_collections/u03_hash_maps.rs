//! # Storing Keys with Associated Values in Hash Maps

use std::collections::HashMap;

fn load_scores() -> HashMap<String, i32> {
	let mut scores: HashMap<String, i32> = HashMap::new();
	scores.insert(String::from("blue"), 10);
	scores.insert(String::from("yellow"), 50);
	println!(" > func: scores loaded");
	scores
}

fn hashmap_definition() {
	let n1 = r#"
	---
	pod: Hash Maps
	- Keys have the same type
	- Values have the same type
	- Types that implement the 'Copy' trait are copied into the hash map
	- Owned values are moved and the hash map is the owner
	- Iterating over a hash map happens in an arbitrary order

	pod: Hash Maps Update Operations
	- Overwrite (insert)
	- Adding key-value only if key isn't present
	- Updating a value based on old value
	---"#;
	println!("{n1}");

	println!("HashMaps");
	let mut scores = load_scores();
	println!(" > main: scores: {scores:?}");
}

fn hashmap_values() {
	println!("HashMaps");
	let mut scores = load_scores();
	println!(" > main: scores: {scores:?}");

	let s1 = scores.get("blue").copied().unwrap_or(0);
	println!(" > main: get s1: {s1}");

	let s2 = scores.get("green").copied().unwrap_or(0);
	println!(" > main: get s2: {s2}");

	println!(" > main: entries");
	for (key, value) in &scores {
		println!(" > {key}={value}");
	}
}

fn hashmap_ownership() {
	println!("HashMaps");

	let k1 = String::from("Orange");
	let v1 = 100;
	println!(" > k1: {k1}, v1: {v1}");

	let mut scores: HashMap<String, i32> = HashMap::new();
	scores.insert(k1, v1);
	println!(" > owned values of k1 and v1, scores: {scores:?}");

	println!(" > k1, v1, error: value used after being moved");
	// println!("Hashmaps: k1: {k1}"); Error: Value used after being moved
}

fn hashmap_updating() {
	println!("HashMaps");
	let mut scores = load_scores();
	println!(" > main: scores: {scores:?}");

	println!(" > main: insert blue");
	scores.insert(String::from("blue"), 1000);
	println!(" > main: scores: {scores:?}");

	println!(" > main: entry green (or_insert)");
	scores.entry(String::from("green")).or_insert(9999);
	println!(" > main: scores: {scores:?}");

	println!(" > main: entry blue (or_insert)");
	scores.entry(String::from("blue")).or_insert(9999);

	println!(" > main: scores: {scores:?}");
}

fn hashmap_old_value() {
	println!("HashMaps");
	let text = "hello world wonderful world";
	println!(" > text: {text}");

	let mut map_reduce: HashMap<&str, i32> = HashMap::new();
	println!(" > words:");
	for word in text.split_whitespace() {
		println!(" > '{word}'");
		let count = map_reduce.entry(word).or_insert(0);
		*count += 1;
	}

	println!(" > map-reduce: {map_reduce:?}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_hashmap_definition() {
		hashmap_definition();
	}

	#[test]
	fn run_hashmap_values() {
		hashmap_values();
	}

	#[test]
	fn run_hashmap_ownership() {
		hashmap_ownership();
	}

	#[test]
	fn run_hashmap_updating() {
		hashmap_updating();
	}

	#[test]
	fn run_hashmap_old_value() {
		hashmap_old_value();
	}
}
