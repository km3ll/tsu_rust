//! # Macros
#[allow(non_local_definitions)]

fn macros_declarative() {
	let n1 = r#"
	---
	pod: Macros
	- A way of writing code that writes other code (metaprogramming)
	- Are expanded before the compiler interprets the code, like implementing a trait on a given type
	- You must define macros or bring them into scope before you call them in a file
	- Can take a variable number of parameters
	- Macro patterns are matched against Rust code structure rather than values

	pod: Metaprogramming
	- Useful for reducing the amount of code you have to write and maintain

	pod: Declarative Macros
	- Also referred to as "macros by example" "macro_rules! macros"
	- Something similar to a Rust match expression
	- Compare literal Rust source code to patterns
	- When matched, code associated with a pattern replaces the code passed to the macro
	- Happens during compilation

	pod: The #[macro_export] Annotation
	- Indicates that this macro should be made available whenever the crate is brought into scope
	- The dollar sign (`$`) declares a variable in the macro system that will contain the Rust code matching the pattern
	- The dollar sign (`$`) makes it clear this is a macro variable as opposed to a regular Rust variable
	---"#;
	println!("{n1}");

	println!("Macro Export");
	#[macro_export]
	macro_rules! vecto {
		( $( $x:expr ),* ) => {
			{
				let mut temp_vec = Vec::new();
				$(
					temp_vec.push($x);
				)*
				temp_vec
			}
		};
	}

	// let mut temp_vec = Vec::new();
	// temp_vec.push(1);
	// temp_vec.push(2);
	// temp_vec.push(3);
	// temp_vec

	let vecto: Vec<i32> = vecto![1, 2, 3];
	println!(" > main: vecto: {vecto:?}");
}

fn macros_procedural() {
	let n1 = r#"
	---
	pod: Procedural Macros
	- Accept some code as an input, operate on that code, and produce some code as an output
	- They do not match against patterns or replace the code with other code as declarative macros do
	- Their definitions must reside in their own crate with a special crate type
	---"#;
	println!("{n1}");
}

fn macros_custom_derive() {
	let n1 = r#"
	---
	pod: Custom Derive Macros
	- Rust doesn’t have reflection capabilities, so it can’t look up the type’s name at runtime
	- We need a macro to generate code at compile time
	- Convention: for a crate named foo, a custom derive procedural macro crate is called foo_derive
	- We need to declare the hello_macro_derive crate as a procedural macro crate
	- The hello_macro_derive function will be called when a user of our library specifies #[derive(HelloMacro)] on a type
	- It’s necessary for our procedural macro to panic on errors because proc_macro_derive functions must return TokenStream rather than Result to conform to the procedural macro API

	pod: Custome Derive Crates
	- The `proc_macro` crate is the compiler’s API that allows us to read and manipulate Rust code from our code
	- The `syn` crate parses Rust code from a string into a data structure that we can perform operations on
	- The `quote` crate turns syn data structures back into Rust code.

	macro: `stringify!()`
	- Built into Rust
	- It takes a Rust expression, such as 1 + 2, and at compile time turns the expression into a string literal, such as "1 + 2"
	- Saves an allocation by converting #name to a string literal at compile time
	---"#;
	println!("{n1}");
}

fn macros_attribute_like() {
	let n1 = r#"
	---
	pod: Attribute-Like Macros
	- Instead of generating code for the `derive` attribute, they allow you to create new attributes
	- Attributes can be applied to other items as well, such as functions
	- An example is the "\#[route]" procedural macro of a framework
	---"#;
	println!("{n1}");

	println!("Attribute-Like Macros");
	println!(" > #[route(GET, \"/\")]");
}

fn macros_function_like() {
	let n1 = r#"
	---
	pod: Function-Like Macros
	- Look like function calls
	- Example: sql!(SELECT * FROM posts WHERE id=1);
	- This macro would parse the SQL statement inside it and check that it’s syntactically correct
	- This macro receives the tokens that are inside the parentheses and returns generated cod
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_macros_declarative() {
		macros_declarative();
	}

	#[test]
	fn run_macros_procedural() {
		macros_procedural();
	}

	#[test]
	fn run_macros_custom_derive() {
		macros_custom_derive();
	}

	#[test]
	fn run_macros_attribute_like() {
		macros_attribute_like();
	}

	#[test]
	fn run_macros_function_like() {
		macros_function_like();
	}
}
