//! # All the Places Patterns Can Be Used

fn patterns_() {
	let n1 = r#"
	---
	pod: Patterns
	- Describe the shape of data
	- A special syntax in Rust for matching against the structure of types
	- When a pattern matches the value, we use the value parts in our code
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_() {
		patterns_();
	}
}
