//! # Applying Concurrency with Async

use std::time::Duration;
use trpl::block_on;

fn concurrency_task() {
	println!("Tasks");

	// trpl::block_on = top-level function can be async
	trpl::block_on(async {
		trpl::spawn_task(async {
			for e1 in 1..=10 {
				println!(" > task1: e1: {e1}");
				trpl::sleep(Duration::from_millis(100)).await;
			}
		});

		for e2 in 1..=5 {
			println!(" > task2: e2: {e2}");
			trpl::sleep(Duration::from_millis(100)).await;
		}
	});

	println!(" > main");
}

fn concurrency_await_task() {
	println!("Awaiting Tasks");

	trpl::block_on(async {
		let handle = trpl::spawn_task(async {
			for e1 in 1..=10 {
				println!(" > task: e1: {e1}");
				trpl::sleep(Duration::from_millis(100)).await;
			}
		});

		println!(" > async: handle: {handle:?}");

		for e2 in 1..=5 {
			println!(" > task: e2: {e2}");
			trpl::sleep(Duration::from_millis(100)).await;
		}

		println!(" > async: waiting for handle");
		handle.await.unwrap();
	});

	println!(" > main");
}

fn concurrency_join() {
	let n1 = r#"
	---
	pod: trpl::join
	- When you give it two futures, it produces a single new future
	- The output is a tuple containing the output of each future you passed in once they both complete
	- Is fair: it checks each future equally often, alternating between them, and never lets one race ahead if the other is ready

	pod: Runtime
	- With threads, the operating system decides which thread to check and how long to let it run
	- Don’t have to guarantee fairness, and they often offer different APIs to let you choose whether or not you want fairness
	---"#;
	println!("{n1}");

	println!("Join Futures");

	trpl::block_on(async {
		println!(" > async: future 1");
		let fut1 = async {
			for e1 in 1..=10 {
				println!(" > task1: e1: {e1}");
				trpl::sleep(Duration::from_millis(100));
			}
		};

		println!(" > async: future 2");
		let fut2 = async {
			for e2 in 1..=5 {
				println!(" > task2: e2: {e2}");
				trpl::sleep(Duration::from_millis(100));
			}
		};

		println!(" > async: await for futures");
		trpl::join(fut1, fut2).await;
	});

	println!(" > main");
}

fn concurrency_message_passing() {
	let n1 = r#"
	---
	pod: Async Blocks
	- When there’s only one async block everything in it runs linearly
	- To get concurrency we need to put the `tx` and `rx` operations in their own async blocks
	-
	---"#;
	println!("{n1}");

	println!("Message Passing");

	trpl::block_on(async {
		println!(" > async: channel");
		let (tx, mut rx) = trpl::channel();

		let values = vec![
			String::from("hi"),
			String::from("from"),
			String::from("future"),
		];

		for val in values {
			let sent = tx.send(val).unwrap();
			println!(" > async: sent: {sent:?}");
			trpl::sleep(Duration::from_millis(100)).await;
		}

		/*
		This implementation waits forever for new messages.
		You will need to shut it down using ctrl-C.

		while let Some(received) = rx.recv().await {
			println!(" > async: received '{received}'");
		}
		 */
	});

	println!(" > main");
}

fn concurrency_fixed_message_passing() {
	println!("Fixed Message Passing");

	trpl::block_on(async {
		println!(" > async: channel");
		let (tx, mut rx) = trpl::channel();

		println!(" > async: Tx Future");

		println!(" > async: tx moved");
		let tx_fut = async move {
			let values = vec![
				String::from("hi"),
				String::from("from"),
				String::from("future"),
			];
			println!(" > async: tx: values: {values:?}");

			for val in values {
				let sent = tx.send(val).unwrap();
				println!(" > async: sent: {sent:?}");
				trpl::sleep(Duration::from_millis(100)).await;
			}
		};
		println!(" > async: tx dropped");

		println!(" > async: Rx Future");
		let rx_fut = async {
			while let Some(received) = rx.recv().await {
				println!(" > async: received: {received}");
			}
		};

		println!(" > async: join futures");
		trpl::join(tx_fut, rx_fut).await;
	});

	println!(" > main");
}

fn concurrency_joining_futures() {
	println!("Joining Futures");

	trpl::block_on(async {
		println!(" > async: channel");
		let (tx1, mut rx0) = trpl::channel();

		println!(" > async: Tx2 Future");
		let tx2 = tx1.clone();
		let tx2_fut = async move {
			let vals = vec![
				String::from("hi"),
				String::from("from"),
				String::from("the"),
				String::from("future"),
			];
			for val in vals {
				let sent = tx2.send(val).unwrap();
				println!(" > async tx2 sent: {sent:?}");
				trpl::sleep(Duration::from_millis(100));
			}
		};

		println!(" > async: Rx0 Future");
		let rx_fut = async {
			while let Some(received) = rx0.recv().await {
				println!(" > async rx0 received: {received}");
			}
		};

		println!(" > async: Tx1 Future");
		let tx1_fut = async move {
			let vals = vec![
				String::from("more"),
				String::from("messages"),
				String::from("for"),
				String::from("you"),
			];
			for val in vals {
				let sent = tx1.send(val).unwrap();
				println!(" > async tx1 sent: {sent:?}");
				trpl::sleep(Duration::from_millis(100)).await;
			}
		};

		trpl::join!(tx1_fut, tx2_fut, rx_fut);
	});

	println!(" > main");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_concurrency_task() {
		concurrency_task();
	}

	#[test]
	fn run_concurrency_await_task() {
		concurrency_await_task();
	}

	#[test]
	fn run_concurrency_join() {
		concurrency_join();
	}

	#[test]
	fn run_concurrency_message_passing() {
		concurrency_message_passing();
	}

	#[test]
	fn run_concurrency_fixed_message_passing() {
		concurrency_fixed_message_passing();
	}

	#[test]
	fn run_concurrency_joining_futures() {
		concurrency_joining_futures();
	}
}
