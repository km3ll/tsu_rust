//! # All the Places Patterns Can Be Used

fn patterns_definition() {
	let n1 = r#"
	---
	pod: Patterns
	- Describe the shape of data
	- A special syntax in Rust for matching against the structure of types
	- When a pattern matches the value, we use the value parts in our code
	- The particular pattern `_` (underscore) will match anything, but it never binds to a variable

	pod: Match Expressions
	- Need to be exhaustive. All possibilities must be accounted for

	pod: Match Arms
	- A pattern and an expression to run if the value matches that arm’s pattern

	pod: If-Let Expressions
	- Rust doesn’t require that the conditions in a series of if let, else if, and else if let arms relate to each other
	- Can also introduce new variables that shadow existing variables in the same way that match arms can
	- Downside: the compiler doesn’t check for exhaustiveness

	pod: While-Let Loop
	- Run for as long as a pattern continues to match

	pod: ForLoop
	- The value that directly follows the keyword `for` is a pattern
	---"#;
	println!("{n1}");
}

fn patterns_match_arms() {
	println!("Match Arms");
	let x = Some(32);
	println!(" > main x: {x:?}");

	match x {
		None => println!(" > match: None"),
		Some(i) => println!(" > match: i+1: {})", i + 1),
	}
}

fn patterns_let_statement() {
	println!("Let Statement");
	let (x, y, z) = (1, 2, 3);
	println!(" > main x: {x}, y: {y}, z: {z}");
}

fn patterns_if_let_expressions() {
	println!("If-Let Expressions");
	let favorite_color: Option<&str> = None;
	let is_tuesday = false;
	let age: Result<u8, _> = "34".parse();

	println!(" > main: favorite_color: {favorite_color:?}");
	println!(" > main: is_tuesday: {is_tuesday:?}");
	println!(" > main: age: {age:?}");

	if let Some(color) = favorite_color {
		println!(" > if-let: Using color {color} as background");
	} else if is_tuesday {
		println!(" > if-let: Tuesday is green day");
	} else if let Ok(age) = age {
		if age > 30 {
			println!(" > if-let: Using purple");
		} else {
			println!(" > if-let: Using orange");
		}
	} else {
		println!(" > if-let: Using blue");
	}
}

fn patterns_while_let() {
	println!("While-Let Loop");

	println!(" > main: channel");
	let (tx, rx) = std::sync::mpsc::channel();

	println!(" > main: threads");
	std::thread::spawn(move || {
		for value in [1, 2, 3] {
			let sent = tx.send(value).unwrap();
			println!(" > thread: sent: {sent:?}");
		}
	});

	println!(" > main: while-let");
	while let Ok(value) = rx.recv() {
		println!(" > main: received: {value}");
	}
}

fn patterns_for_loops() {
	println!("For Loops");

	let vec1 = vec!['a', 'b', 'c'];
	println!(" > main: vec1: {vec1:?}");

	for (index, value) in vec1.iter().enumerate() {
		println!(" > value: {value} at index {index}");
	}
}

fn print_coordinates(&(x, y): &(i32, i32)) {
	println!(" > func: point: ({x}, {y})");
}

fn patterns_function_parameters() {
	println!("Function Parameters");
	let point = (3, 5);
	println!(" > main: point: {point:?}");
	print_coordinates(&point)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_patterns_definition() {
		patterns_definition();
	}

	#[test]
	fn run_patterns_match_arms() {
		patterns_match_arms();
	}

	#[test]
	fn run_patterns_let_statement() {
		patterns_let_statement();
	}

	#[test]
	fn run_patterns_if_let_expressions() {
		patterns_if_let_expressions();
	}

	#[test]
	fn run_patterns_while_let() {
		patterns_while_let();
	}

	#[test]
	fn run_patterns_for_loops() {
		patterns_for_loops();
	}

	#[test]
	fn run_patterns_function_parameters() {
		patterns_function_parameters();
	}
}
