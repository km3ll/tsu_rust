//! # Rc Smart Pointer

use std::rc::Rc;

#[derive(Debug)]
struct Database {}

#[derive(Debug)]
struct AuthService {
    db: Rc<Database>,
}

#[derive(Debug)]
struct ContentService {
    db: Rc<Database>,
}

fn rc_smart_pointer_moved() {
    let n1 = r#"
    ---
    pod: Reference Counted Smart Pointer (Rc)
    - Shared ownership
    - Not included in the prelude
    - Can only be used in single-threaded applications
    - Only allows immutable shared ownership of a value

    pod: Rc::clone()
    - Doesn't actually clone, instead it increments the reference count
    ---"#;
    println!("{n1}");

    println!("Rc Smart Pointer");
    let db = Database {};
    println!(" > db: {db:?}");

    // let auth_service = AuthService { db: db };
    // let content_service = AuthService { db: db };
    println!(" > error: use of moved value 'db'");
}

fn rc_smart_pointer_shared_reference() {
    println!("Rc Smart Pointer");

    let db: Rc<Database> = Rc::new(Database {}); // Rc: 1
    println!(" > rc=1 db: {db:?}");

    let auth_service = AuthService { db: Rc::clone(&db) }; // Rc: 2
    println!(" > rc=2 auth_service: {auth_service:?}");

    let content_service = AuthService { db: Rc::clone(&db) }; // Rc: 3
    println!(" > rc=3 content_service: {content_service:?}");

    println!(" > rc dropped");
} // Rc is dropped

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_rc_smart_pointer_moved() {
        rc_smart_pointer_moved();
    }

    #[test]
    fn run_rc_smart_pointer_shared_reference() {
        rc_smart_pointer_shared_reference();
    }
}
