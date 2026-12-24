//! # A Closer Look at the Traits for Async

use std::pin::Pin;
use std::task::{Context, Poll};

fn async_traits_futures() {
	let n1 = r#"
	---
	trait: `Future`
	- Uses a `Poll` enum with two variants: `Ready(T)` and `Pending`
	- Many futures will panic if polled again after becoming ready (similar to `Iterator::next`)
	- A runtime polls each future it is responsible for, putting the future back to sleep when it is not yet ready
	- Moving a Future means moving the state machine Rust creates for us
	- Any object that has a reference to itself is unsafe to move, because references always point to the actual memory address of whatever they refer to

	pod: Pin Type
	- Pin is a wrapper for pointer-like types such as `&`, `&mut`, `Box`, and `Rc`
	- Technically, Pin works with types that implement the `Deref` or `DerefMut` traits
	- When we pin a value by wrapping a pointer to that value in Pin, it can no longer move
	- If a pointer moves around, but the data it points to is in the same place, there’s no potential problem
	- The Box pointer can still move around freely

	pod: Marker Traits
	- Exist only to tell the compiler it’s safe to use the type implementing a given trait in a particular context

	trait: `Unpin`
	- Informs the compiler that a given type does not need to uphold any guarantees about whether the value in question can be safely moved
	- Marker trait, similar to the `Send` and `Sync`
	- Has no functionality of its own
	---"#;
	println!("{n1}");

	trait Future {
		type Output;

		// Required method
		fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
	}

	enum Poll<T> {
		Ready(T),
		Pending,
	}
}

fn async_traits_streams() {
	let n1 = r#"
	---
	trait: `Streams`
	- Similar to asynchronous iterators
	---"#;
	println!("{n1}");

	trait Stream {
		type Item;

		fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_async_traits_futures() {
		async_traits_futures();
	}

	#[test]
	fn run_async_traits_streams() {
		async_traits_streams();
	}
}
