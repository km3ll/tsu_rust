#![allow(unused_variables)]
use minigrep::{search, search_case_insensitive};
use std::{env, error::Error, fs, process};

fn main() {
    println!("Minigrep");

    let args: Vec<String> = env::args().collect();
    println!(" > main: args: {args:?}");
    // dbg!(&args);

    let config = Config::build(&args).unwrap_or_else(|err| {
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
    fn build(args: &[String]) -> Result<Config, &'static str> {
        println!(" > impl: build()");
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query: String = args[1].clone();
        let path: String = args[2].clone();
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