use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

fn main() {
    // read the first command line argument
    let args: Vec<String> = env::args().collect();
    let keyword = match args.get(1) {
        Some(k) => k.as_str(),
        None => {
            eprintln!("Usage: go-core <keyword>");
            process::exit(1);
        }
    };

    // locate shortcuts.txt next to go-core.exe
    let config_path = get_config_path()
    let content = match fs::read_to_string(&config_path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Path to file does not exist");
            process::exit(1);
        }
    }

    // content is a bunch of strings, so we loop thru them, match them somehow, put them in a vec that we should initialize first
    let mut entries: Vec<String> = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("#") {
            continue;
        }
        if let Some((key,val)) = line.split_once("=") {
            entries.push((key.trim(), val.trim()));
        }
    }

    // Handle `go-core list`
    if keyword == "list" {
        for (key, val) in &entries {
            println!("{:<10} -> {}", key, val);
        }
        return;
    }

    // Find matching shortcut
    match entries.iter().find(|(k, _)| *k == keyword) {
        Some((_, target)) => println!("{}", target),
        None => {
            eprintln!("Unknown keyword: '{}'", keyword);
            process::exit(1);
        }
    }

    println!("{}", target);
}

fn get_config_path() {
    let mut path = env::current_exe().expect("Failed to locate executable path");
    path.set_file_name("shortcuts.txt");
    path
}