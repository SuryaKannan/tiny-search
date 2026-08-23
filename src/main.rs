use std::collections::HashMap;
use std::env;
use std::fs;
use std::io;
use std::path::Path;

static DATA_PATH: &str = "data";

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <query_string>", args[0]);
        std::process::exit(1);
    }

    let query = &args[1];

    let mut index: HashMap<String, String> = HashMap::new();

    let data_path = Path::new(DATA_PATH);

    let mut indices: Vec<String> = Vec::new();

    if data_path.is_dir() {
        println!("-----------------------------------");
        println!("building index...\n");

        for entry in fs::read_dir(data_path)? {
            let entry = entry?;
            let file_path = entry.path();

            if file_path.is_file() {
                if let Some(name_os_str) = file_path.file_name() {
                    let file_key = name_os_str.to_string_lossy().into_owned();

                    match fs::read_to_string(&file_path) {
                        Ok(content) => {
                            index.insert(file_key, content);
                        }
                        Err(e) => eprintln!("Failed to read file {:?}: {}", file_path, e),
                    }
                }
            }
        }
        println!("{:#?}", index);
        println!("-----------------------------------");
    } else {
        println!("{:?} is not a valid directory.", data_path);
    }

    for (key, value) in &index {
        if value.contains(query) {
            indices.push(key.clone());
        }
    }

    println!("Matching files: {}", indices.join(", "));
    
    Ok(())
}
