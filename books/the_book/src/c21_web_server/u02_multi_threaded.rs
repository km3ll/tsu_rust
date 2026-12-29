//! # From a Single-Threaded to a Multithreaded Server

fn multi_threaded_() {
	let n1 = r#"
	---
	pod: Thread Pool
	- A group of spawned threads that are ready and waiting to handle a task
	- When a thread is done processing its task, it’s returned to the pool of idle threads
	- Allows you to process connections concurrently, increasing the throughput of your server

	pod: Throughput Models
	- Thread Pool
	- Fork/Join model
	- Single-Threaded Async I/O Model
	- Multi-Threaded Async I/O Model

	pod: Pooling Implementations
	- The `thread::spawn` functions expects to get some code the thread should run as soon as the thread is created
	- A `Worker` picks up code that needs to be run and runs the code in its thread (kitchent at a restaurant)

	pod: Mutex Poisoned State
	- Acquiring a lock might fail if the mutex is in a `poisoned state`
	- Can happen if some other thread panicked while holding the lock rather than releasing the lock
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_() {
		multi_threaded_();
	}
}
