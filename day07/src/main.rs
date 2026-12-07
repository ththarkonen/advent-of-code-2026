use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;
mod shovellib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments[1];

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    let nodes = shovellib::parse_node_locations( &lines );
    let shovel_ii = nodes.get("SHOVEL").unwrap().0;
    let shovel_jj = nodes.get("SHOVEL").unwrap().1;

    println!("{:?}", nodes.get("BJ"));
    println!("{:?}", nodes.get("HWTJG"));
    println!("{:?}", nodes.get("PWP"));
    
    println!("Part 1: {},{}", shovel_ii, shovel_jj);
    println!("Part 2: {}", 2);

    Ok(())
}