//! # Basics of Smart Pointers

fn smart_pointers_definition() {
    let n1 = r#"
	---
	pod: Pointer
	- A variable that contains (points to) an address of some memory location
	- Doesn't contain the actual value

	pod: Smart Pointer
	- Implemented as data structures that have additional metadata and capabilities

	pod: Rc Smart Pointer
	- To have multiple owners of data
	- When no owners remain, the pointer cleans up the data from memory

	pod: Box Smart Pointer
	- To reference data stored in the heap and memory
	- The variable is stored on the stack, but the value it points to is stored on the heap
	- The star `*` is needed to dereference the value that is pointed to
	- Pointers take a fixed amount of memory (fixed size)
	- The Box pointer is the owner of the value
	---"#;
    println!("{n1}");

    println!("Box Smart Pointer");

    let val1: f64 = 0.625;
    println!(" > val1: {val1}");

    let box1: Box<f64> = Box::new(0.625);
    println!(" > box1: {box1:?}");

    println!(" > val1 == box1: {}", val1 == *box1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_smart_pointers_definition() {
        smart_pointers_definition();
    }
}
