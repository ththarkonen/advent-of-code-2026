use std::env;
use std::io;
use std::path::Path;

use tools::file_readers::read_lines;
mod idlib;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = arguments.get(1)
                        .map(String::as_str)
                        .unwrap_or("test.txt");

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    let ids = idlib::counts_ids( &lines );
    let mut sorted_ids: Vec<(i32,i32)>;

    sorted_ids = ids.into_iter().collect();
    sorted_ids.sort_by_key(|x| x.1);

    let result_most_common: i32 = sorted_ids
                                 .iter()
                                 .rev()
                                 .take(3)
                                 .map(|id| id.0)
                                 .product();

    let result_least_common: i32 = sorted_ids
                                  .iter()
                                  .take(3)
                                  .map(|id| id.0)
                                  .product();

    println!("{:?}", sorted_ids);
    println!("Part 1: {}", result_most_common);
    println!("Part 2: {}", result_least_common);

    Ok(())
}
