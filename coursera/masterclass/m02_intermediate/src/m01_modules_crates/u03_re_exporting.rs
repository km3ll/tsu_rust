//! # Re-Exporting using Pub use

fn re_exporting() {
    let n1 = r#"
	---
	pod: The `pub use` syntax
	- Allows to re-export an item from our top level module, without making the module public
	- Only specific items will be visible to the outside world
	---"#;
    println!("{n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_re_exporting() {
        re_exporting();
    }
}
