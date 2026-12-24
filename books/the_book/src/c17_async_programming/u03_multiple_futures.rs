//! # Working With Any Number of Futures

use std::cmp::max;
use std::thread;
use std::time::Duration;
use trpl::Either;

fn slow(name: &str, ms: u64) {
	thread::sleep(Duration::from_millis(ms));
	println!(" > func: {name} ran for {ms}ms");
}

async fn timeout<F: Future>(future_to_try: F, max_time: Duration) -> Result<F::Output, Duration> {
	println!(" > func: timeout for max time: {max_time:?}");
	let max_time_fut = trpl::sleep(max_time);

	match trpl::select(future_to_try, max_time_fut).await {
		Either::Left(output) => Ok(output),
		Either::Right(_) => Err(max_time),
	}
}

fn yielding_control_definition() {
	let n1 = r#"
	---
	pod: Yielding Control to Runtime
	- Rust only pauses `async` blocks and hands control back to a runtime at an `await` point
	- Everything between `await` points is synchronous

	pod: Starving Other Futures
	- Doing a bunch of work in an async block without an await point
	- That future will block any other futures from making progress
	- Futures hand control back to the runtime only after carrying out their operations
	---"#;
	println!("{n1}");
}

fn yielding_control_multitasking() {
	let n1 = r#"
	---
	pod: Cooperative Multitasking
	- Each future has the power to determine when it hands over control via `await` points
	- Each future has the responsibility to avoid blocking for too long
	---"#;
	println!("{n1}");

	println!("Cooperative Multitasking");

	trpl::block_on(async {
		let op1_fut = async {
			let name = "op1";
			println!(" > async: {name} started");

			slow(name, 30);
			trpl::yield_now().await;
			slow(name, 20);
			trpl::yield_now().await;
			slow(name, 10);
			trpl::yield_now().await;

			let name = "op1";
			println!(" > async: {name} finished");
		};

		let op2_fut = async {
			let name = "op2";
			println!(" > async: {name} started");

			slow(name, 75);
			trpl::yield_now().await;
			slow(name, 25);
			trpl::yield_now().await;
			slow(name, 35);
			trpl::yield_now().await;

			let name = "op2";
			println!(" > async: {name} finished");
		};

		trpl::join(op1_fut, op2_fut).await;
	});

	println!(" > main");
}

fn yielding_control_custom_timeout() {
	println!("Custom Timeout");

	trpl::block_on(async {
		let seconds = 2;
		println!(" > async: slow future for {seconds}secs");
		let slow_fut = async {
			trpl::sleep(Duration::from_secs(seconds)).await;
			println!(" > async: finished after {seconds}secs");
		};

		match timeout(slow_fut, Duration::from_millis(10)).await {
			Ok(msg) => println!(" > async: success with msg: {msg:?}"),
			Err(duration) => println!(" > async: failure after {}ms", duration.as_millis()),
		}
	});

	println!(" > main");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_yielding_control_definition() {
		yielding_control_definition();
	}

	#[test]
	fn run_yielding_control_multitasking() {
		yielding_control_multitasking();
	}

	#[test]
	fn run_yielding_control_custom_timeout() {
		yielding_control_custom_timeout();
	}
}
