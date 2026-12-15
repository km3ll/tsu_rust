//! # Putting It All Together: Futures, Tasks, and Threads

use std::thread;
use std::time::Duration;

fn all_together() {
	let n1 = r#"
	---
	pod: Threads
	- Some embedded systems don’t have an OS at all, so they also don’t have threads
	- Threads act as a boundary for sets of synchronous operations; concurrency is possible between threads
	- Threads are somewhat “fire and forget”; they have no native equivalent to a future, so they simply run to completion without being interrupted except by the operating system itself

	pod: Tasks
	- A task is similar to a thread, but instead of being managed by the operating system, it’s managed by library-level code: the runtime
	- Tasks act as a boundary for sets of asynchronous operations; concurrency is possible both between and within tasks
	- Tasks can (at least in some runtimes) be moved around between threads

	pod: Futures
	- Futures are Rust’s most granular unit of concurrency

	pod: Work Stealing
	- Under the hood, some runtimes are multithreaded by default
	- Transparently moving tasks around between threads, based on how the threads are currently being utilized
	---"#;
	println!("{n1}");
}

fn all_together_mix() {
	println!("Thread And Async Together");

	println!(" > main");
	let (tx, mut rx) = trpl::channel();

	println!(" > main: spawn thread");
	thread::spawn(move || {
		for i in 1..=10 {
			let sent = tx.send(i).unwrap();
			println!(" > thread: sent: {sent:?}");
			thread::sleep(Duration::from_millis(50));
		}
	});

	println!(" > main: block on async");
	trpl::block_on(async {
		while let Some(received) = rx.recv().await {
			println!(" > async: received: {received}");
		}
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_all_together() {
		all_together();
	}

	#[test]
	fn run_all_together_mix() {
		all_together_mix();
	}
}
