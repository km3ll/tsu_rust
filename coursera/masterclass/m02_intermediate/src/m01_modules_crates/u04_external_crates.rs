//! # Using External Crates
use array_tool::vec::*;

fn external_array_tool() {
    let n1 = r#"
	---
	pod: The `array_tool` crate
	- Usage, versions, dependencies, and dependents
	---"#;
    println!("{n1}");

    println!("Array Tools");
    println!(" > main: intersect");
    let vec1 = vec![2, 3, 4];
    println!("   > vec1: {vec1:?}");
    let vec2 = vec![1, 2, 3];
    println!("   > vec2: {vec2:?}");
    let res = vec1.intersect(vec2);
    println!("   > res: {res:?}");

    println!(" > main: union");
    let vec1 = vec![4, 7, 0];
    println!("   > vec1: {vec1:?}");
    let vec2 = vec![2, 1, 8];
    println!("   > vec2: {vec2:?}");
    let res = vec1.union(vec2);
    println!("   > res: {res:?}");

    println!(" > main: is_unique");
    let vec1 = vec![1, 2, 3];
    println!("   > vec1: {vec1:?}");
    println!("   > is_unique: {}", vec1.is_unique());
    let vec2 = vec![4, 4, 5];
    println!("   > vec2: {vec2:?}");
    println!("   > is_unique: {}", vec2.is_unique());

    println!(" > main: unique");
    let vec1 = vec![1, 2, 2, 3, 3, 4, 5, 5, 6, 7, 7, 8];
    println!("   > vec1: {vec1:?}");
    println!("   > vec1: unique: {:?}", vec1.unique());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_external_array_tool() {
        external_array_tool();
    }
}
