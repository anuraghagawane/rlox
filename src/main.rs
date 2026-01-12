use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        panic!("Too Many Arguments");
    } else if args.len() == 2 {
        run_file(&args[1]);
    } else {
        run_prompt();
    }
}

fn run_file(path: &str) {
    println!("Running the runFile {path}");
}

fn run_prompt() {
    println!("Running the runPrompt")
}
