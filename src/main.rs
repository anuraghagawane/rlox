use std::io::{self, Write};
use std::{env, fs, process, str};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        eprintln!("Error: Too Many Arguments");
        eprintln!("Usage: {} [script]", args[0]);
        process::exit(1);
    } else if args.len() == 2 {
        run_file(&args[1]);
    } else {
        run_prompt();
    }
}

fn run_file(path: &str) {
    println!("Running the runFile {path}");
    let data = fs::read(path).unwrap_or_else(|err| {
        eprintln!("{err}");
        process::exit(1);
    });
    let string_data = str::from_utf8(&data).unwrap_or_else(|err| {
        eprintln!("Invalid UTF-8 in File: {}", err);
        process::exit(1);
    });
    run(string_data);
}

fn run_prompt() {
    println!("Running the runPrompt");
    loop {
        print!(">> ");
        io::stdout().flush().expect("Failed to flush stdout");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        run(&input);
    }
}

fn run(source: &str) {
    println!("{source}");
}
