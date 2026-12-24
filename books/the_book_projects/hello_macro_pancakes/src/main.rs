use hello_macro::HelloMacro;
use hello_macro_derive::HelloMacro;

#[derive(Debug, HelloMacro)]
struct Pancakes;

fn main() {
    let p1 = Pancakes {};
    println!(" > main: {p1:?}");
    Pancakes::hello_macro();
}
