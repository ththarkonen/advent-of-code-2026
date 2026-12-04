use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;

mod treelib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments.get(1).map(String::as_str).unwrap_or("test.txt");

    let input_path = Path::new( FOLDER_NAME ).join(filename);

    let lines = read_lines(input_path);
    let tree_map = treelib::parse_tree_map( &lines );
    let tree_types = treelib::count_tree_squares( &tree_map );

    println!("Part 1: {}", tree_types[0]);
    println!("Part 2: {}", tree_types[1]);
    Ok(())
}