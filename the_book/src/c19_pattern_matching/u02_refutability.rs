//! # Refutability: Whether a Pattern Might Fail to Match

fn refutability_definition() {
	let n1 = r#"
	---
	pod: Refutability
	- Whether a pattern might fail to match
	- Match arms must use refutable patterns, except for the last arm, which should match any remaining values with an irrefutable pattern

	pod: Refutable Patterns
	- Can fail to match for some possible value. Example: let x = 5
	- The if-let, while-let expressions and let...else

	pod: Irrefutable Patterns
	- Will match for any possible value passed. Example: if let Some(x)
	- Function parameters, let statements, and for loops

	pod: Errors and Warnings
	- Error E0005: refutable pattern in local binding
	- Warning: unreachable `else` clause
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_refutability_definition() {
		refutability_definition();
	}
}
