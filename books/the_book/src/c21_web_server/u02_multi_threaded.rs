//! # From a Single-Threaded to a Multithreaded Server

fn single_threaded_() {
	let n1 = r#"
	---
	pod: 
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_() {
		single_threaded_();
	}
}
