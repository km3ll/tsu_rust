pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    //unimplemented!();
    println!(" > func: search()");
    contents
        .lines()
        .filter(|line| {
            println!(" > func: filter()");
            line.contains(query)
        })
        .collect()
}

pub fn search_v1<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    //unimplemented!();
    println!(" > func: search()");
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    println!(" > func: search_case_insensitive()");

    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duck tape.";
        assert_eq!(vec!("safe, fast, productive."), search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUst";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";
        assert_eq!(
            vec!("Rust:", "Trust me."),
            search_case_insensitive(query, contents)
        );
    }
}
