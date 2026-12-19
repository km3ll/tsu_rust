//! # Implementing an Object-Oriented Design Pattern

fn oo_design_() {
	let n1 = r#"
	---
	pod: The State Pattern
	- We define a set of states a value can have internally
	- The states are represented by a set of state objects
	- The value's behavior changes based on its state
	- Each state object is responsible for its own behavior and state
	- The value that holds a state object knows nothing about the different behavior of the states
	- Each state is responsible for its own rules
	- One downside of the state pattern is that, because the states implement the transitions between states, some of the states are coupled to each other

	pod: Self Syntax
	- Rather than having self, &self, or &mut self as the first parameter of the method, we have self: Box<Self>
	- This syntax takes ownership of Box<Self>, invalidating the old state so that the state value of the Post can transform into a new state

	pod: Intentionally Unused Variables
	- Prefixing a variable with an underscore (`_`)
	- You're explicitly telling the compiler that you know the variable is unused
	- The variable is still bound and its value is still available inside the scope
	
	pod: Encoded Workflow
	- We’ve now encoded the blog post workflow into the type system
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_() {
		oo_design_();
	}
}
