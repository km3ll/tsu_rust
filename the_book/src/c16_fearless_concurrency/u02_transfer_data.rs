//! # Transfer Data Between Threads with Message Passing

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn transfer_channel() {
	let n1 = r#"
	---
	pod: Channel
	- A general programming concept by which data is sent from one thread to another
	- Has two halves: a transmitter and a receiver
	- Is said to be closed if either the transmitter or receiver half is dropped
	- Used for chat systems or to perform parts of calculations and send the parts to one thread that aggregates the results

	pod: MPSC Channel
	- Multiple Producer, Single Consumer
	- Tx = Transmiter
	- Rx = Receiver

	pod: Transmitter
	- The spawned thread needs to own the transmitter to be able to send messages through the channel
	- The send method returns a Result<T, E> type, so if the receiver has already been dropped, the send operation will return an error

	pod: Receiver `recv` method
	- Blocks the main thread’s execution and wait until a value is sent down the channel
	- When the transmitter closes, `recv` will return an error to signal that no more values will be coming

	pod: Receiver `try_recv` method
	- Doesn't block
	- Returns a Result<T, E> immediately:
	- Ok value holding a message if one is available
	- Err value if there aren’t any messages this time
	- We could write a loop that calls `try_recv` every so often
	---"#;
	println!("{n1}");

	println!("MPSC Channel");
	let (tx, rx) = mpsc::channel();

	thread::spawn(move || {
		let sent = String::from("hi");
		println!(" > thread: sent: {sent}");
		tx.send(sent).unwrap()
	});

	let received = rx.recv().unwrap();
	println!(" > main: received: {received}");
}

fn transfer_ownership() {
	println!("MPSC Channel");
	let (tx, rx) = mpsc::channel();

	thread::spawn(move || {
		let sent = String::from("hello");
		println!(" > thread: sent: {sent}");
		tx.send(sent);

		println!(" > thread: error: 'sent' used after being moved");
	});

	let received = rx.recv().unwrap();
	println!(" > main: received: {received}");
}

fn transfer_multiple_values() {
	let n1 = r#"
	---
	pod: Receiver
	- Can be treated as an iterator in a `for-loop`
	---"#;
	println!("{n1}");

	println!("MPSC Channel");
	let (tx, rx) = mpsc::channel();

	thread::spawn(move || {
		let vals = vec![
			String::from("hi"),
			String::from("from"),
			String::from("thread"),
		];
		println!(" > thread: vals: {vals:?}");

		for val in vals {
			println!(" > thread: sent: {val}");
			tx.send(val).unwrap();
			thread::sleep(Duration::from_millis(200));
		}
	});

	for received in rx {
		println!(" > main: received: {received}");
	}
}

fn transfer_multiple_producers() {
	let n1 = r#"
	---
	pod: Producer
	- Cloning the transmitter creates multiple threads that can send values
	---"#;
	println!("{n1}");

	println!("MPSC Channel");
	let (tx1, rx) = mpsc::channel();
	let tx2 = tx1.clone();

	thread::spawn(move || {
		let vals = vec![String::from("hi"), String::from("there")];
		println!(" > thread_1: vals: {vals:?}");

		for val in vals {
			println!(" > thread_1: sent: {val}");
			tx1.send(val).unwrap();
			thread::sleep(Duration::from_millis(200));
		}
	});

	thread::spawn(move || {
		let vals = vec![String::from("hello"), String::from("motto")];
		println!(" > thread_2: vals: {vals:?}");

		for val in vals {
			println!(" > thread_2: sent: {val}");
			tx2.send(val).unwrap();
			thread::sleep(Duration::from_millis(100));
		}
	});

	for received in rx {
		println!(" > main: received: {received}");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_transfer_multiple_producers() {
		transfer_multiple_producers();
	}

	#[test]
	fn run_transfer_multiple_values() {
		transfer_multiple_values();
	}

	#[test]
	fn run_transfer_ownership() {
		transfer_ownership();
	}

	#[test]
	fn run_transfer_channel() {
		transfer_channel();
	}
}
