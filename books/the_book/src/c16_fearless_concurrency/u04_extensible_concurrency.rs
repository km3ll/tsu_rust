//! # Extensible Concurrency with Send and Sync

fn extensible_concurrency() {
	let n1 = r#"
	---
	trait: `Send`
	- Ownership of values of the type implementing `Send` can be transferred between threads
	- The smart pointer `Rc<T>` cannot implement `Send`. It is implemented for use in single-threaded situations

	trait: `Sync`
	- It is safe for the type implementing `Sync` to be referenced from multiple threads
	- The smart pointer `Rc<T>` also doesn’t implement Sync
	- The RefCell<T> and Cell<T> types don't implement Sync

	pod: Extensible Concurrency
	- Manually implementing these traits involves implementing unsafe Rust code
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_extensible_concurrency() {
		extensible_concurrency();
	}
}
