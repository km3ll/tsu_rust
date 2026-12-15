use hello_gui::{Button, Screen, SelectBox};

fn main() {
    println!("Trait Objects");

    let screen = default_screen();
    println!(" > main: screen.run()");
    screen.run()
}

fn default_button() -> Button {
    Button {
        width: 50,
        height: 10,
        label: String::from("OK"),
    }
}

fn default_select_box() -> SelectBox {
    SelectBox {
        width: 75,
        height: 10,
        options: vec![
            String::from("Yes"),
            String::from("No"),
            String::from("Maybe"),
        ],
    }
}

fn default_screen() -> Screen {
    Screen {
        components: vec![Box::new(default_button()), Box::new(default_select_box())],
    }
}
