//! # Using Threads to Run Code Simultaneously

use std::{thread, time::Duration};

fn threads_definition() {
	let n1 = r#"
	---
	pod: Concurrent Programming
	- Different parts of a program execute independently

	pod: Parallel Programming
	- Different parts of a program execute at the same time

	pod: Race Conditions
	- Threads are accessing data or resources in an inconsistent order

	pod: Deadlocks
	- Two threads are waiting for each other, preventing both threads from continuing
	---"#;
	println!("{n1}");
}

fn threads_spawn() {
	let n1 = r#"
	---
	pod: New Threads
	- Call the `thread::spawn` function and pass it a closure
	- When the main thread completes, all spawned threads are shut down
	- There is no guarantee on the order in which threads run
	- We can't guarantee that spawned threads will get to run at all
	---"#;
	println!("{n1}");

	println!("Threads");
	thread::spawn(|| {
		for i in 1..=10 {
			println!(" > thread: i: {i}");
			thread::sleep(Duration::from_millis(1))
		}
	});

	for i in 1..=5 {
		println!(" > main: i: {i}");
		thread::sleep(Duration::from_millis(100))
	}
}

fn threads_join_handle() {
	let n1 = r#"
	---
	pod: JoinHandle<T>
	- Owned value that, when we call the `join()` method on it, will wait for its thread to finish
	- `join` on the handle blocks the thread currently running until the thread represented by the handle terminates
	- Blocking a thread means that thread is prevented from performing work or exiting
	---"#;
	println!("{n1}");

	println!("Thread JoinHandle");
	let handle = thread::spawn(|| {
		for i in 1..=5 {
			println!(" > thread: i: {i}");
			thread::sleep(Duration::from_millis(5));
		}
	});

	for i in 1..=10 {
		println!(" > main: i: {i}");
		thread::sleep(Duration::from_millis(10));
	}

	println!(" > main: join()");
	handle.join().unwrap();
}

fn threads_move_closures() {
	let n1 = r#"
	---
	pod: Move Closures
	- The closure will take ownership of the values it uses from the environment
	- Transferring ownership of values from one thread to another
	- The `move` keyword before the closure, forces the closure to take ownership of the values it’s using
	---"#;
	println!("{n1}");

	println!("Move Closures");

	let vec1 = vec![1, 2, 3];
	println!(" > main: vec1: {vec1:?}");

	// closure may outlive the current function,
	// but it borrows `v`, which is owned by the current function
	// let handle = thread::spawn(|| {...}

	let handle = thread::spawn(move || {
		println!(" > thread: vec1: {vec1:?}");
	});

	handle.join().unwrap();

	println!(" > main: error: borrow of moved value vec1:");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_threads_move_closures() {
		threads_move_closures();
	}

	#[test]
	fn run_threads_join_handle() {
		threads_join_handle();
	}

	#[test]
	fn run_threads_spawn() {
		threads_spawn();
	}

	#[test]
	fn run_threads_definition() {
		threads_definition();
	}
}
