//! # Pattern Syntax

use crate::c19_pattern_matching::u03_pattern_syntax::Message::ChangeColor;
use rand::Rng;
use serde::de::Unexpected::Bool;

fn syntax_definition() {
	let n1 = r#"
	---
	pod: Pattern Syntax
	- Matching literals
	- Named variables
	- Multiple patterns
	- Ranges of values
	- Structs
	- Enums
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

#[derive(Debug)]
struct Point {
	x: i32,
	y: i32,
}

fn syntax_structs() {
	let n1 = r#"
	---
	pod: Match Structs
	- List the name of the struct field, and the variables created from the pattern will have the same names
	- Destructure with literal values as part of the struct pattern rather than creating variables
	---"#;
	println!("{n1}");

	println!("Structs");

	let p1 = Point { x: 0, y: 7 };
	println!(" > main: p1: {p1:?}");

	let Point { x: a, y: b } = p1;
	println!(" > main: a: {a}, b: {b}");

	let Point { x, y } = p1;
	println!(" > main: x: {x}, y: {y}");

	let p3 = Point {
		x: rand::thread_rng().gen_range(0..=10),
		y: rand::thread_rng().gen_range(0..=10),
	};
	println!(" > main: p3: {p3:?}");
	match p3 {
		Point { x, y: 0 } => println!(" > match: on the x axis at {x}"),
		Point { x: 0, y } => println!(" > match: on the y axis at {y}"),
		Point { x, y } => println!(" > match: on neither axis: ({x}, {y})"),
	}
}

#[derive(Debug)]
enum Message {
	Quit,
	Move { x: i32, y: i32 },
	Write(String),
	ChangeColor(i32, i32, i32),
}

fn syntax_enums() {
	let n1 = r#"
	---
	pod: Match Enums
	- For enum variants without any data We can only match on the literal value (no variables)
	---"#;
	println!("{n1}");

	let msg = ChangeColor(0, 160, 255);
	println!(" > main: msg: {msg:?}");

	match msg {
		Message::Quit => println!(" > match: Quit variant"),
		Message::Move { x, y } => println!(" > match: move to x: {x} and y: {y}"),
		Message::Write(text) => println!(" > match: write text: {text}"),
		ChangeColor(r, g, b) => {
			println!(" > match: change color to red {r}, green {g}, and blue {b}")
		}
	}
}

fn syntax_nested() {
	#[derive(Debug)]
	enum Color {
		Rgb(i32, i32, i32),
		Hsv(i32, i32, i32),
	}

	#[derive(Debug)]
	enum Message {
		Quit,
		Move { x: i32, y: i32 },
		Write(String),
		ChangeColor(Color),
	}

	println!("Nested Structs And Enums");

	let msg = Message::ChangeColor(Color::Hsv(0, 160, 255));
	println!(" > main: msg: {msg:?}");

	match msg {
		Message::ChangeColor(Color::Rgb(r, g, b)) => {
			println!(" > match: change color to red {r}, green {g}, and blue {b}")
		}
		Message::ChangeColor(Color::Hsv(h, s, v)) => {
			println!(" > match: change color to hue {h}, saturation {s}, and value {v}")
		}
		_ => (),
	};
}

fn syntax_complex_types() {
	let n1 = r#"
	---
	pod: Complex Types
	- To break complex types into their component parts
	- To use the values we’re interested in separately
	---"#;
	println!("{n1}");

	println!("Complex Types");
	let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });

	println!(" > main: feet: {feet}, inches: {inches}");
	println!(" > main: x: {x}, y: {y}");
}

fn syntax_ignoring_parameters() {
	let n1 = r#"
	---
	pod: Underscore Wildcard
	- Matches any value but not bind to the value

	pod: Starting Name with Underscore (_)
	- When implementing a trait but the function body doesn’t need one of the parameters
	- To avoid getting a compiler warning about unused function parameters
	---"#;
	println!("{n1}");

	fn foo(_: i32, y: i32) {
		println!(" > func: only using y: {y}");
	}

	println!("Underscore Wildcard");
	let x = 4;
	let y = 30;

	println!(" > main: x: {x}, y: {y}");
	foo(x, y)
}

fn syntax_nested_underscore() {
	println!("Nested Underscore");

	let mut setting = Some(5);
	let new_setting = Some(10);
	println!(" > main: setting: {setting:?}, new_setting: {new_setting:?}");

	match (setting, new_setting) {
		(Some(_), Some(_)) => println!(" > match: can't override an existing value"),
		_ => setting = new_setting,
	}
	println!(" > match: setting: {setting:?}");

	println!("Nested Particular Values");

	let numbers = (2, 4, 8, 16, 32);
	println!(" > main: numbers: {numbers:?}");

	match numbers {
		(first_, _, _, _, fifth) => println!(" > match: first: {first_}, fifth: {fifth}"),
	}
}

fn syntax_unused_variable() {
	let n1 = r#"
	---
	pod: Unused Variable
	- Useful to create a variable you won’t use yet, such as when you’re prototyping
	- Start the name of the variable with an underscore to tell Rust not to warn you about the unused variable
	- The syntax `_name` still binds the value to the variable
	---"#;
	println!("{n1}");

	println!("Unused Variable");

	let s = Some(String::from("Hello"));
	println!(" > main: s: {s:?}");

	if let Some(_s) = s {
		println!(" > if-let: found a string");
	}

	println!(" > main error: value 's' used after being moved");
}

fn syntax_remaining_parts() {
	#[derive(Debug)]
	struct Point {
		x: i32,
		y: i32,
		z: i32,
	}

	let n1 = r#"
	---
	pod: Dot-Dot (..) Syntax
	- To use specific parts and ignore the rest
	- The syntax `..` will expand to as many values as it needs to be
	- Using `..` must be unambiguous.
	---"#;
	println!("{n1}");

	println!("Dot-Dot Syntax");
	let origin = Point { x: 0, y: 0, z: 0 };
	println!(" > main: origin: {origin:?}");

	match origin {
		Point { x, .. } => println!(" > match: x is {x}"),
	}

	println!("Expanded");
	let numbers = (2, 4, 8, 16, 32, 64, 128);
	println!(" > main: numbers: {numbers:?}");

	match numbers {
		(first, .., last) => println!(" > match: first: {first}, last: {last}"),
	}
}

fn syntax_match_guards() {
	let n1 = r#"
	---
	pod: Match Guard
	- An additional if condition that must also match for an arm to be chosen
	- The condition can use variables created in the pattern
	- Downside: the compiler doesn't check for exhaustiveness when match guard expressions are involved
	- Solves the pattern-shadowing problem
	- We can use outer values in the match guard
	- Allows to use the `or` (`|`) operator in a match guard to specify multiple patterns
	- The if condition applies to the whole pattern
	---"#;
	println!("{n1}");

	println!("Match Guard");

	let num = Some(rand::thread_rng().gen_range(1..=50));
	println!(" > main: num: {num:?}");

	match num {
		Some(x) if x % 2 == 0 => println!(" > match: number {x} is even"),
		Some(x) => println!(" > match: the number {x} is odd"),
		None => (),
	}

	println!("Solved Pattern-Shadowing");
	let a = Some(rand::thread_rng().gen_range(45..=55));
	let b = rand::thread_rng().gen_range(45..=55);

	match a {
		Some(50) => println!(" > match: got 50"),
		Some(n) if n == b => println!(" > match: matched n = {b}"),
		_ => println!(" > match: default a: {a:?}, b: {b}"),
	}

	println!("Or Operator");

	let x1: i32 = rand::thread_rng().gen_range(1..=10);
	let is_active: bool = rand::random();
	println!(" > main: x1: {x1}, is_active: {is_active}");

	match x1 {
		4 | 5 | 6 if is_active => println!(" > match: yes"),
		_ => println!(" > match: no"),
	}
}

fn syntax_bindings() {
	let n1 = r#"
	---
	pod: At (@) Operator
	- Creates a variable that holds a value at the same time it tests that value for a pattern match
	- Captures whatever value matches the pattern (e.g. range) in a variable
	- Example: `id: id @ 1..=5` vs `id: 1..=5`
	---"#;
	println!("{n1}");

	#[derive(Debug)]
	enum Message {
		Hello { id: i32 },
	}

	println!("At @ Operator");

	let msg = Message::Hello {
		id: rand::thread_rng().gen_range(1..=20),
	};
	println!(" > main: msg: {msg:?}");

	match msg {
		Message::Hello { id: id @ 3..=7 } => println!(" > match: first range: {id}"),
		Message::Hello { id: 10..=15 } => println!(" > match: second range"),
		Message::Hello { id } => println!(" > match: another range: {id}"),
	}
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
	fn run_syntax_structs() {
		syntax_structs();
	}

	#[test]
	fn run_syntax_enums() {
		syntax_enums();
	}

	#[test]
	fn run_syntax_nested() {
		syntax_nested();
	}

	#[test]
	fn run_syntax_complex_types() {
		syntax_complex_types();
	}

	#[test]
	fn run_syntax_ignoring_parameters() {
		syntax_ignoring_parameters();
	}

	#[test]
	fn run_syntax_nested_underscore() {
		syntax_nested_underscore();
	}

	#[test]
	fn run_syntax_unused_variable() {
		syntax_unused_variable();
	}

	#[test]
	fn run_syntax_remaining_parts() {
		syntax_remaining_parts();
	}

	#[test]
	fn run_syntax_match_guards() {
		syntax_match_guards();
	}

	#[test]
	fn run_syntax_bindings() {
		syntax_bindings();
	}
}
