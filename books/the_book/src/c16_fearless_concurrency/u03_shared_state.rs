//! # Shared-State Concurrency

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

fn shared_definition() {
	let n1 = r#"
	---
	pod: Mutex
	- An abbreviation for MUTual EXclusion
	- Allows only one thread to access some data at any given time
	- Guards the data it holds via the locking system

	pod: Lock
	- A data structure that keeps track of who currently has exclusive access to the data

	pod: Mutex Rules
	- You must attempt to acquire the lock before using the data
	- You must unlock the data so that other threads can acquire the lock
	---"#;
	println!("{n1}");
}

fn shared_mutex_single_thread() {
	let n1 = r#"
	---
	pod: Mutex `lock()` Method
	- Blocks the current thread so that it can’t do any work until it’s our turn to have the lock
	- Fails if another thread holding the lock panicked

	pod: MutexGuard Type
	- Implements `Deref` to point at our inner data
	- Implements `Drop` that releases the lock automatically when it goes out of scope
	---"#;
	println!("{n1}");

	println!("Mutex Single-Threaded Context");

	let mu1 = Mutex::new(5);
	println!(" > outer: mu1: {mu1:?}");

	{
		let mut num = mu1.lock().unwrap();
		*num = 10;
		println!(" > inner num: {num:?}");
	}

	println!(" > outer: mu1: {mu1:?}");
}

fn shared_mutex_multi_thread() {
	let n1 = r#"
	---
	pod: Arc<T> Atomic Reference Counting
	- A type like Rc<T> that is safe to use in concurrent situations

	pod: Atomic Type
	- An atomically reference-counted type
	- Works like primitive types but is safe to share across threads
	---"#;
	println!("{n1}");

	println!("Atomic Reference Counting");

	let counter: Arc<Mutex<i32>> = Arc::new(Mutex::new(0));
	let mut handles: Vec<JoinHandle<()>> = vec![];

	println!(" > main: counter: {counter:?}");

	for _ in 0..10 {
		let counter: Arc<Mutex<i32>> = Arc::clone(&counter);
		let handle: JoinHandle<()> = thread::spawn(move || {
			let mut num = counter.lock().unwrap();
			*num += 1;
			println!(" > thread: num: {num}");
		});
		handles.push(handle);
	}

	println!(" > main: handle.join()");
	for handle in handles {
		handle.join().unwrap();
	}

	println!(" > main: counter: {}", *counter.lock().unwrap());
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_shared_mutex_multi_thread() {
		shared_mutex_multi_thread();
	}

	#[test]
	fn run_shared_mutex_single_thread() {
		shared_mutex_single_thread();
	}

	#[test]
	fn run_shared_definition() {
		shared_definition();
	}
}
