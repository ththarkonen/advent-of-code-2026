use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;
mod passwordlib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments.get(1).map(String::as_str).unwrap_or("test.txt");

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    let ( seed, start, length) = passwordlib::parse_lines( &lines );
    let password_1 = passwordlib::extend_seed( &seed, &start, &length);
    let password_2 = passwordlib::backward_seed( &seed, &start, &length, &100000000000000);

    println!("Part 1: {}", password_1);
    println!("Part 2: {}", password_2);

    Ok(())
}