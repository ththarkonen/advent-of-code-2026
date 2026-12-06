use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;
mod microwavelib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments[1];

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    let operations = microwavelib::parse_operations( &lines );
    let unique_states = microwavelib::n_operations( &3, &operations);
    let unique_states_all = microwavelib::max_operations( &operations );
    
    let mut result_part_1 = 0;
    let mut result_part_2 = 0;
    
    for state in unique_states {
        result_part_1 += state; 
    };

    for state in unique_states_all {
        result_part_2 += state; 
    };

    println!("Part 1: {}", result_part_1);
    println!("Part 2: {}", result_part_2);

    Ok(())
}
