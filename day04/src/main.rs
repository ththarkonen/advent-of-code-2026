use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;

mod barcodelib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments.get(1).map(String::as_str).unwrap_or("test.txt");

    let input_path = Path::new( FOLDER_NAME ).join(filename);

    let lines = read_lines(input_path);

    println!("{:?}", lines);

    let minimum_lengths = barcodelib::compute_minimum_pattern_lengths( &lines );

    let result = minimum_lengths.iter().sum::<usize>();

    println!("{:?}", minimum_lengths);
    println!("{:?}", result);

    println!("Part 1: {}", 1);
    println!("Part 2: {}", 2);
    Ok(())
}