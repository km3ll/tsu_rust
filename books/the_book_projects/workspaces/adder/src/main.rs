#![allow(unused)]

fn main() {
    let num = 10;
    println!("Hello, world!");
    println!("{num} plus one is {}", add_one::add_one(num));
    println!("{num} plus two is {}", add_two::add_two(num));
}

fn workspaces_definition() {
    let n1 = r#"
    ---
    pod: Workspace
    - A set of packages that share the same 'Cargo.lock' and target directory
    - The root's Cargo file defines a [workspace] section instead of a [package] section
    - The crates in a workspace are meant to depend on each other
    - All crates use the same version of all dependencies (no additional copies downloaded)
    ---"#;
    println!("{n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_workspaces_definition() {
        workspaces_definition();
    }
}
