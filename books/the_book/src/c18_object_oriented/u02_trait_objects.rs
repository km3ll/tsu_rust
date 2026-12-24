//! # Using Trait Objects to Abstract over Shared Behavior

fn trait_objects() {
	let n1 = r#"
	---
	pod: Generic Type vs Trait Object
	- A generic type parameter can be substituted with only one concrete type at a time
	- Trait objects allow for multiple concrete types to fill in for the trait object at runtime
	- Rust won’t compile our code if the values don’t implement the traits that the trait objects need

	pod: Duck Typing
	- Concept from Dynamically Typed Languages
	- If it walks like a duck and quacks like a duck, then it must be a duck

	pod: Static Dispatch
	- Code that results from the monomorphization process performed on generics by the compiler
	- The compiler generates nongeneric implementations of functions and methods for each concrete type that we use in place of a generic type parameter

	pod: Dynamic Dispatch
	- When the compiler can’t tell at compile time which method you’re calling
	- In dynamic dispatch cases, the compiler emits code that at runtime will know which method to call
	- At runtime, Rust uses the pointers inside the trait object to know which method to call
	- Pointer lookup incurs a runtime cost that doesn’t occur with static dispatch
	- Dynamic dispatch also prevents the compiler from choosing to inline a method’s code, which in turn prevents some optimizations
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_trait_objects() {
		trait_objects();
	}
}
