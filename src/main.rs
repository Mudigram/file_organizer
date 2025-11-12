use std::env;
use std::fs;
// use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <directory-path>");
        std::process::exit(1);
    }

    let dir = &args[1];
    println!("Organizing files in: {}", dir);

     let entries = match fs::read_dir(dir) {
        Ok(iter) => iter,
        Err(err) => {
            eprintln!("Failed to read directory '{}': {}", dir, err);
            std::process::exit(1);
        }
    };

    // 5) Iterate through entries and print each path
    for entry_result in entries {
        match entry_result {
            Ok(entry) => {
                let path = entry.path();
                // Print the full path (Path implements Debug pretty printing)
                if path.is_file() {
    if let Some(name) = path.file_name() {
        println!("File: {:?}", name);
    }
} else if path.is_dir() {
    println!("Dir: {:?}", path.file_name());
}

            }
            Err(err) => {
                // If one entry can't be read, show error but keep going
                eprintln!("Failed to read a directory entry: {}", err);
            }
        }
    }
    
}
