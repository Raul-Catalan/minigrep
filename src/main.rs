use std::env;
use std::fs;

fn main() {
    // Grab the passed in arguments from the command line
    let args: Vec<String> = env::args().collect();

    let config = parse_config(&args);

    // Temporarily Print these arguments
    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    // Read the target file
    let contents =
        fs::read_to_string(config.file_path).expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

struct Config {
    query: String,
    file_path: String,
}

fn parse_config(args: &[String]) -> Config {
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config { query, file_path }
}
