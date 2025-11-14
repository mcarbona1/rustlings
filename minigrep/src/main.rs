use std::{env, error::Error, fs, process};

use minigrep::{search, search_case_insensitive};

#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub insensitive: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            Err("Not enough arguments!")
        } else {
            Ok(Config {
                query: args[1].clone(),
                file_path: args[2].clone(),
                insensitive: env::var("IGNORE_CASE").is_ok(),
            })
        }
    }
}

fn main() {
    let args: Vec<_> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err_str| {
        eprintln!("Error: {err_str}");
        process::exit(1);
    });

    if let Err(error) = run(config) {
        eprintln!("Error occurred: {error}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if !config.insensitive {
        search(&config.query, &contents)
    } else {
        search_case_insensitive(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}
