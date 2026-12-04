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

    let minimum_lengths = barcodelib::compute_minimum_pattern_lengths( &lines );
    let minimum_length_2 = barcodelib::compute_minimum_length_eff( &lines.join("") );

    let result = minimum_lengths.iter().sum::<usize>();

    println!("Part 1: {}", result);
    println!("Part 2: {}", minimum_length_2);
    Ok(())
}