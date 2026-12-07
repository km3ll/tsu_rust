use the_book::c01_introduction::u04_hello_test::add_two;
mod common;

#[test]
fn it_adds_two() {
	println!("Integration Tests");

	println!(" > main");
	common::setup();

	let result = add_two(3);
	println!(" > main: result: {result}");
	assert_eq!(5, result)
}
