//! # The Orphan Rule

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        println!(" > impl: eq()");
        self.x == other.x && self.y == other.y
    }
}

#[derive(Debug)]
struct PointWrapper(Point);

impl PartialEq for PointWrapper {
    fn eq(&self, other: &Self) -> bool {
        println!(" > impl: eq()");
        self.0.x == other.0.x && self.0.y == other.0.y
    }
}

fn orphan_rule() {
    let n1 = r#"
    ---
    pod: The Orphan Rule
    - In order to implement a trait on a given type either the trait or the type must be defined in the current crate
    - Only traits defined in current crate can be implemented for arbitrary types
    - A wrapper alternative would be creating a tuple struct
    ---"#;
    println!("{n1}");

    println!("The Orphan Rule");
    let p1 = PointWrapper(Point { x: 3, y: 1 });
    let p2 = PointWrapper(Point { x: 3, y: 1 });
    let p3 = PointWrapper(Point { x: 8, y: 2 });

    println!(" > p1: {p1:?}");
    println!(" > p2: {p2:?}");
    println!(" > p3: {p3:?}");

    println!(" > p1 == p2: {}", p1 == p2);
    println!(" > p1 == p3: {}", p1 == p3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_orphan_rule() {
        orphan_rule();
    }
}
