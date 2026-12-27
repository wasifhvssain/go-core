use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process;

fn main() {
    // read the first command line argument
    let args: Vec<String> = env::args().collect();
    let command = match args.get(1) {
        Some(k) => k.as_str(),
        None => {
            eprintln!("Usage: go-core <keyword>");
            process::exit(1);
        }
    };

    // locate shortcuts.txt next to go-core.exe
    let config_path = get_config_path();
    let contents = fs::read_to_string(&config_path).unwrap_or_default();

    let mut entries: Vec<(String, String)> = contents
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            line.split_once('=')
                .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        })
        .collect();

    match command {
        "list" => {
            for (key, val) in &entries {
                println!("{:<10} -> {}", key, val);
            }
        }
        "add" => {
            let key = args.get(2).unwrap_or_else(|| {
                eprintln!("Usage: go-core add <key> <path-or-url>");
                process::exit(1);
            });
            let raw_target = args.get(3).unwrap_or_else(|| {
                eprintln!("Usage: go-core add <key> <path-or-url>");
                process::exit(1);
            });

            // Expand "." to the current working directory
            let target = if raw_target == "." {
                env::current_dir()
                    .expect("Failed to get current directory")
                    .to_string_lossy()
                    .to_string()
            } else {
                raw_target.clone()
            };

            // Remove existing entry if updating an existing key
            entries.retain(|(k, _)| k != key);
            entries.push((key.clone(), target.clone()));
            save_entries(&config_path, &entries);
            eprintln!("Added: {} -> {}", key, target);
        }
        "remove" => {
            let key = args.get(2).unwrap_or_else(|| {
                eprintln!("Usage: go-core remove <key>");
                process::exit(1);
            });

            let before = entries.len();
            entries.retain(|(k, _)| k != key);
            if entries.len() == before {
                eprintln!("Keyword '{}' not found.", key);
                process::exit(1);
            }
            save_entries(&config_path, &entries);
            eprintln!("Removed: {}", key);
        }
        keyword => match entries.iter().find(|(k, _)| k == keyword) {
            Some((_, target)) => println!("{}", target),
            None => {
                eprintln!("Unknown keyword: '{}'", keyword);
                process::exit(1);
            }
        },
    };
}

fn save_entries(path: &PathBuf, entries: &[(String, String)]) {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("Failed to open shortcuts.txt for writing");

    for (k, v) in entries {
        writeln!(file, "{}={}", k, v).expect("Failed to write entry");
    }
}

fn get_config_path() -> PathBuf {
    let mut path = env::current_exe().expect("Failed to locate executable path");
    path.set_file_name("shortcuts.txt");
    path
}