//! # Futures and the Async Syntax

fn futures_async_() {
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
		futures_async_();
	}
}
