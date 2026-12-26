use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let keyword = match args.get(1) {
        Some(k) => k.as_str(),
        None => {
            eprintln!("Usage: go-core <keyword>");
            process::exit(1);
        }
    };

    let target = match keyword {
        "cli" => r"D:\go-cli",
        "docs" => r"C:\Users\Public\Documents",
        "github" => "https://github.com",
        _ => {
            eprintln!("Unknown keyword: '{}'", keyword);
            process::exit(1);
        }
    };

    println!("{}", target);
}
