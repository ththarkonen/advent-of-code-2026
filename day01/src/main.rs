use std::env;
use std::io;
use std::path::Path;
use tools::file_readers::read_lines;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = &arguments[1];

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    for line in lines {
        for part in line.split("") {
            print!("{}", part.to_owned() + " ");
        }
        println!()
    }

    Ok(())
}
