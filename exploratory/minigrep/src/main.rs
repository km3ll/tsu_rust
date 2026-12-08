#![allow(unused_variables)]
use minigrep::{search, search_case_insensitive};
use std::{env, error::Error, fs, process};

fn main() {
    println!("Minigrep");

    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1)
    });
    println!(" > main: config: {config:?}");

    if let Err(err) = run(config) {
        eprintln!("Application error: {err}");
        process::exit(1)
    }
}

#[derive(Debug)]
pub struct Config {
    query: String,
    path: String,
    ignore_case: bool,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        println!(" > impl: build()");

        println!(" > impl: next()");
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            path,
            ignore_case,
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.path)?;
    println!(" > func: run()");

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    println!(" > func: found {} matches", results.len());
    for line in results {
        println!("   {line}");
    }

    Ok(())
}

mod tests {

    #[test]
    fn run_definition() {
        let n1 = r#"
        ---
        pod: Function args()
        - The first value in the arguments vector is the name of the binary

        macro: `dbg!()`
        - Prints and returns the value of a given expression for quick and dirty
        - Uses the Debug implementation of the type of the given expression
        - Prints the value to stderr, the source location of the macro invocation and the source code of the expression
        - Example: `let b = dbg!(a * 2) + 1;`

        pod: Error Handling
        - A call to `panic!()` is more appropriate for a programming problem than a usage problem
        - Many programmers expect `new()` functions to never fail
        - The `build()` function can do validations and return a `Result` type

        macro: `unimplemented!()`
        - Indicates unimplemented code by panicking with a message of "not implemented"
        - Allows your code to type-check, which is useful if you are prototyping

        pod: Command Line Programs
        - Are expected to send error messages to the standard error stream
        - We can still see error messages on the screen even if we redirect the standard output stream to a file

        macro: `eprintln!()`
        - Prints to the standard error, with a newline
        - Equivalent to the `println!` macro, except that output goes to `io::stderr` instead of `io::stdout`
        - Use `eprintln!` only for error and progress messages.
        - Use `println!` instead for the primary output of your program.
        ---"#;
        println!("{n1}");
    }
}
