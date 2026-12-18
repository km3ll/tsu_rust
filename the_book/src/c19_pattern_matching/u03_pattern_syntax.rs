//! # Pattern Syntax

use rand::Rng;

fn syntax_definition() {
	let n1 = r#"
	---
	pod: Pattern Syntax
	- Matching literals
	- Named variables
	- Multiple patterns
	- Ranges of values
	---"#;
	println!("{n1}");
}

fn syntax_matching_literals() {
	println!("Matching Literals");
	let x = rand::thread_rng().gen_range(1..=10);

	println!(" > main: x: {x}");
	match x {
		1 => println!(" > one"),
		2 => println!(" > two"),
		3 => println!(" > three"),
		_ => println!(" > anything"),
	}
}

fn syntax_named_variables() {
	let n1 = r#"
	---
	pod: Named Variables
	- Irrefutable patterns that match any value
	- Each of these kinds of expressions starts a new scope
	- Variables declared as part of a pattern inside these expressions will shadow those outside the constructs
	---"#;
	println!("{n1}");

	println!("Named Variables");
	let x = Some(5);
	let y = 10;

	println!(" > main: x: {x:?}, y: {y}");
	match x {
		Some(50) => println!(" > match: got 50"),
		Some(y) => println!(" > match: y = {y}"),
		_ => println!(" > match: default x: {x:?}"),
	}
}

fn syntax_multiple_patterns() {
	let n1 = r#"
	---
	pod: Multiple Patterns
	- You can match multiple patterns using the `|` syntax, which is the pattern `or` operator
	---"#;
	println!("{n1}");

	println!("Multiple Patterns");
	let x = rand::thread_rng().gen_range(1..=10);
	println!(" > main: x: {x}");

	match x {
		1 | 2 => println!(" > match: one or two"),
		3 => println!(" > match: three"),
		4 | 5 => println!(" > match: four or five"),
		_ => println!(" > anything"),
	}
}

fn syntax_ranges() {
	let n1 = r#"
	---
	pod: Matching Ranges
	- Ranges are only allowed with numeric or char values
	---"#;
	println!("{n1}");

	println!("Match Numbers Range");
	let x = rand::thread_rng().gen_range(1..=20);
	println!(" > main: x: {x}");

	match x {
		1..=10 => println!(" > match: one through ten"),
		_ => println!(" > match: something else"),
	}

	println!("Match Chars Range");
	let x = 'c';
	println!(" > main: x: {x}");

	match x {
		'a'..='j' => println!(" > match: early ASCII letter"),
		'k'..='z' => println!(" > match: late ASCII letter"),
		_ => println!(" > match: something else"),
	}
}

fn syntax_() {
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
	fn run_syntax_definition() {
		syntax_definition();
	}

	#[test]
	fn run_syntax_matching_literals() {
		syntax_matching_literals();
	}

	#[test]
	fn run_syntax_named_variables() {
		syntax_named_variables();
	}

	#[test]
	fn run_syntax_multiple_patterns() {
		syntax_multiple_patterns();
	}

	#[test]
	fn run_syntax_ranges() {
		syntax_ranges();
	}

	#[test]
	fn run_() {
		syntax_();
	}
}
