//! # Cargo tools to Visualize Module Hierarchy

fn hierarchy_definition() {
    let n1 = r#"
	---
	pod: Modules
	- Defined with the `mod` keyword
	- The file themselves don't define module borders
	---"#;
    println!("{n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_hierarchy_definition() {
        hierarchy_definition();
    }
}
