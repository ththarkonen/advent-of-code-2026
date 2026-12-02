use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;

mod waypoints;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments[1];

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let color_path = Path::new( FOLDER_NAME ).join("colors.txt");

    let lines = read_lines(input_path);
    let colors = read_lines( color_path);

    let distance_map = waypoints::parse_distance_map( &colors[0] );
    let distances = waypoints::compute_traveled_distances("r", &lines[0], &distance_map);

    println!("Part 1: {}", distances.0);
    println!("Part 2: {}", distances.1);

    Ok(())
}