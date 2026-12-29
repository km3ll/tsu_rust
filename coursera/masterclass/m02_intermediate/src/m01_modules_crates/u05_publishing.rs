//! # Publishing Your Crate

fn publishing() {
    let n1 = r#"
	---
	pod: Documentation
	- Start with `///` for entities and functions
	- Start with `//!` for general purpose details
	- Accept markdown format such as headers and code blocks

	pod: Crates.io
	- Package attributes: name, version, edition, authors, description, license
	- Cargo `--allow-dirty` flag pushes files into crates.io without commiting it to GitHub
	- Published crates remain forever at crates.io
	- The `Yank` command stops a crate from being downloaded
	---"#;
    println!("{n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_publishing() {
        publishing();
    }
}
