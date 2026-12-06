use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;
mod lightlib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments[1];

    let target = 2026;
    let references = [
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ].to_vec();

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    let connections = lightlib::parse_lights( &lines );
    let center_id = lightlib::find_center( &connections );
    let id_location = lightlib::compute_location( &target, &references, &connections);

    println!("Part 1: {}", center_id);
    println!("Part 2: {},{}", id_location.0, id_location.1);

    Ok(())
}