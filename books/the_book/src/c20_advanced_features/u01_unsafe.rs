//! # Unsafe Rust

use std::slice;

fn unsafe_superpowers() {
	let n1 = r#"
	---
	pod: The `unsafe` Keyword
	- Only gives you access to the Unsafe Superpowers
	- Doesn’t turn off the borrow checker or disable any of Rust’s other safety checks

	pod: Unsafe Rust
	- Keep unsafe blocks small; you’ll be thankful later
	- It’s best to enclose such code within a safe abstraction and provide a safe API

	pod: Unsafe Superpowers
	- Dereference a raw pointer
	- Call an unsafe function or method
	- Access or modify a mutable static variable
	- Implement an unsafe trait
	- Access fields of unions
	---"#;
	println!("{n1}");
}

fn unsafe_dereferencing() {
	let n1 = r#"
	---
	pod: Raw Pointers
	- Can be immutable (`*const T`) or mutable (`*mut T`)
	- Immutable meant that the pointer can't be directly assigned to after being dereferenced
	- We can create raw pointers in safe code, but we can’t dereference raw pointers and read the data being pointed to
	- Creating a pointer does no harm. It's only when accessign the value that we might deal with invalid data

	pod: Raw Pointer Features
	- Are allowed to ignore the borrowing rules by having both immutable and mutable pointers or multiple mutable pointers to the same location
	- Aren’t guaranteed to point to valid memory
	- Are allowed to be null
	- Don’t implement any automatic cleanup
	---"#;
	println!("{n1}");

	println!("Raw Pointers");

	let mut number: i32 = 5;
	println!(" > main: number: {number}");

	let r1: *const i32 = &raw const number;
	let r2: *mut i32 = &raw mut number;

	unsafe {
		println!(" > unsafe: * const r1: {}", *r1);
		println!(" > unsafe: *mut r2: {}", *r2);
	}
}

fn unsafe_function_or_method() {
	let n1 = r#"
	---
	pod: Unsafe Blocks
	- Call to unsafe function requires unsafe block
	---"#;
	println!("{n1}");

	unsafe fn dangerous() {
		println!(" > unsafe: func: dangerous");
	}

	println!("Unsafe Functions");
	println!(" > main");
	unsafe { dangerous() }
}

fn unsafe_safe_abstraction() {
	let n1 = r#"
	---
	pod: Borrow Checker
	- Ccan’t understand that we’re borrowing different parts of the slice
	It only knows that we’re borrowing from the same slice twice
	---"#;
	println!("{n1}");

	fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
		println!(" > func: values: {values:?}, mid: {mid}");

		let len: usize = values.len();
		let ptr: *mut i32 = values.as_mut_ptr();
		assert!(mid <= len);

		unsafe {
			println!(" > unsafe");
			(
				slice::from_raw_parts_mut(ptr, mid),
				slice::from_raw_parts_mut(ptr.add(mid), len - mid),
			)
		}
	}

	println!("Safe Abstraction");

	let mut vec1: Vec<i32> = vec![1, 2, 3, 4, 5, 6];
	let r1 = &mut vec1[..];
	let (p1, p2) = split_at_mut(r1, 3);

	println!(" > main: p1: {p1:?}, p2: {p2:?}");
}

fn unsafe_extern() {
	let n1 = r#"
	---
	pod: The `extern` Keyword
	- To interact with code written in another language
	- Facilitates the creation and use of a Foreign Function Interface (FFI)
	- Functions declared within extern blocks must also be marked unsafe

	pod: The `safe` Keyword
	- Some FFI functions are safe to call, so we can use the `safe` keyword
	- Does not inherently make a function safe
	- It's like a promise you are making to Rust that it is safe


	pod: Application Binary Interface (ABI)
	- Within the `unsafe extern "C"`, we list the names and signatures of external functions from another language
	- The "C" part defines which application binary interface (ABI) the external function uses
	---"#;
	println!("{n1}");

	unsafe extern "C" {
		safe fn abs(input: i32) -> i32;
	}

	println!("External Code");
	println!(" > main");
	unsafe {
		println!(" > unsafe: abs value of -3 according to C: {}", abs(-3));
	}
}

fn unsafe_mangling() {
	let n1 = r#"
	---
	pod: Mangling
	- When a compiler renames a function adding more information for other parts of the compilation process to consume but is less human readable
	- This is unsafe because there might be name collisions across libraries without the built-in mangling
	---"#;
	println!("{n1}");

	#[unsafe(no_mangle)]
	pub extern "C" fn call_from_c() {
		println!(" > unsafe: func: just called a Rust function from C!");
	}
}

fn unsafe_mutable_static() {
	let n1 = r#"
	---
	pod: Static (Global) Variables
	- Similar to constants
	- Static variables can only store references with the 'static lifetime
	- Accessing an immutable static variable is safe
	- Values in a static variable have a fixed address in memory
	- Using their value will always access the same data
	- Accessing and modifying mutable static variables is unsafe

	pod: Constants
	- Are allowed to duplicate their data whenever they’re used

	pod: SAFETY
	- Whenever we write an unsafe function, it is idiomatic to write a comment starting with SAFETY and explaining what the caller needs to do to call the function safely
	- Likewise, whenever we perform an unsafe operation, it is idiomatic to write a comment starting with SAFETY to explain how the safety rules are upheld
	---"#;
	println!("{n1}");

	println!("Immutable Static Variables");

	static GREETING: &str = "Hello, pod!";
	println!(" > GREETING: {GREETING}");

	println!("Mutable Static Variables");

	/// SAFETY: Calling this from more than a single thread at a time is undefined
	/// behavior, so you *must* guarantee you only call it from a single thread at
	/// a time.
	static mut COUNTER: u32 = 0;

	unsafe fn add_to_count(inc: u32) {
		println!(" > func: add_to_count()");
		unsafe {
			println!(" > unsafe: inc: {inc}");
			COUNTER += inc;
		}
	}

	println!(" > main");
	unsafe {
		// SAFETY: This is only called from a single thread.
		add_to_count(3);
		println!(" > unsafe: COUNTER: {}", *(&raw const COUNTER));
	}
}

fn unsafe_trait() {
	let n1 = r#"
	---
	pod: Unsafe Trait
	- A trait is unsafe when at least one of its methods has some invariant that the compiler can’t verify
	- We declare both the trait and its implementation as unsafe
	---"#;
	println!("{n1}");

	unsafe trait Foo {
		// methods
	}

	unsafe impl Foo for i32 {
		// method implementation
	}
}

fn unsafe_miri() {
	let n1 = r#"
	---
	pod: Miri
	- Official Rust tool for detecting undefined behavior
	- Whereas the borrow checker is a static tool that works at compile time,
	- Miri is a dynamic tool that works at runtime
	- Checks your code by running your program, or its test suite, and detecting when you violate Rust rules
	- It only catches problems with code that actually gets run (good testing techniques)
	- Just because Miri doesn’t catch a bug doesn’t mean there isn’t a problem
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_unsafe_superpowers() {
		unsafe_superpowers();
	}

	#[test]
	fn run_unsafe_dereferencing() {
		unsafe_dereferencing();
	}

	#[test]
	fn run_unsafe_function_or_method() {
		unsafe_function_or_method();
	}

	#[test]
	fn run_unsafe_safe_abstraction() {
		unsafe_safe_abstraction();
	}

	#[test]
	fn run_unsafe_extern() {
		unsafe_extern();
	}

	#[test]
	fn run_unsafe_mutable_static() {
		unsafe_mutable_static();
	}

	#[test]
	fn run_unsafe_trait() {
		unsafe_trait();
	}

	#[test]
	fn run_unsafe_miri() {
		unsafe_miri();
	}
}
