//! # Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams

fn async_fundamentals() {
	let n1 = r#"
	---
	pod: Asynchronous Programming
	- An abstraction that lets us express our code in terms of potential pausing points and eventual results
	- Takes care of the details of coordination for us

	pod: CPU-Bound or Compute-Bbound Operation
	- Limited by the computer’s potential data processing speed within the CPU or GPU, and how much of that speed it can dedicate to the operation
	- Example: a video export

	pod: I/O-Bound Operation
	- Limited by the speed of the computer’s input and output; it can only go as fast as the data can be sent across the network
	- Example: a video download

	pod: Concurrency
	- When an individual works on several different tasks before any of them is complete

	pod: Parallelism
	- When the team splits up a group of tasks by having each member take one task and work on it alone

	pod: Serial
	- Work that could only happen in a series, one task after the other
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_async_fundamentals() {
		async_fundamentals();
	}
}
