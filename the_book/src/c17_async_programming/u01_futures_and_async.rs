//! # Futures and the Async Syntax

fn futures_async_definition() {
	let n1 = r#"
	---
	pod: Future
	- A value that may not be ready now but will become ready at some point in the future. Provided as a trait
	- Each future Hold their own information about the progress that has been made and what "ready" means
	- Lazy by dafault: they don’t do anything until you ask them to with the `await` keyword

	pod: `async` Keyword
	- Applied to blocks and functions to specify that they can be interrupted and resumed

	pod: `await` Keyword
	- To wait for a Future to become ready

	pod: Polling
	- The process of checking with a future to see if its value is available yet

	pod: Async Blocks vs Functions
	- A `block` marked with async, gets compiled into a unique, anonymous data type that implements the Future trait
	- A `function` marked with async, gets compiled into a non-async function whose body is an async block
	---"#;
	println!("{n1}");
}

fn futures_async_runtime() {
	let n1 = r#"
	---
	pod: Runtime
	- Crate that manages the details of executing asynchronous code
	- A program's main function can initialize a runtime, but it’s not a runtime itself
	- Tradeoffs for high-throughput web servers with many CPU cores and a large amount of RAM
	- Tradeoffs for microcontrollers with a single core, a small amount of RAM, and no heap allocation ability

	pod: Executor
	- The part of a runtime responsible for executing the async code

	pod: Await Points
	- Every place where the code uses the `await` keyword
	- Represent places where control is handed back to the runtime

	pod: Invisible State Machine (example)
	- Initial { url: &'a str },
	- GetAwaitPoint { url: &'a str },
	- TextAwaitPoint { response: trpl::Response }

	pod: Either Type
	- No notion of success or failure baked into Either
	- Uses Left and Right to indicate “one or the other”
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_futures_async_runtime() {
		futures_async_runtime();
	}

	#[test]
	fn run_futures_async_definition() {
		futures_async_definition();
	}
}
