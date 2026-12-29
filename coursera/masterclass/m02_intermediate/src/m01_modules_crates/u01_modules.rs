//! # Rust Modules (Part 1)

fn modules_crates() {
    let n1 = r#"
	---
	pod: Library Crates
	- Don't have any entry points which means that we cannot run them directly
	- The code may contain either 0 or 1 library crate
	- The lib.rs should be used for sharing functionality

	pod: Binary Crates
	- We can have 1 (main crate) or more binary crates

	pod: Modules
	- By default, every crate has a single module, and that module is the crate itself
	- Parent modules cannot see child module functions
	- Child modules can see parent module functions by default
	- Functions within a module can access each other (residing at the same level)

	pod: The `pub` Keyword
	- By default fields within a struct are private even though the structure itself is public
	- Making an enum public, will make all of its variants public
	---"#;
    println!("{n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_modules_crates() {
        modules_crates();
    }
}
