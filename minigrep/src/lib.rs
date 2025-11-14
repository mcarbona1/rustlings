pub fn search<'a>(needle: &str, haystack: &'a str) -> Vec<&'a str> {
    let mut found = Vec::new();

    for line in haystack.lines() {
        if line.contains(needle) {
            found.push(line);
        }
    }

    found
}

pub fn search_case_insensitive<'a>(needle: &str, haystack: &'a str) -> Vec<&'a str> {
    let query = needle.to_lowercase();
    let mut found = Vec::new();

    for line in haystack.lines() {
        if line.to_lowercase().contains(&query) {
            found.push(line);
        }
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
