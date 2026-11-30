use std::env;
use std::io;
use std::path::Path;
use tools::file_readers::read_lines;

const FOLDER_NAME: &str = env!("CARGO_MANIFEST_DIR");

fn main() -> io::Result<()> {

    let arguments: Vec<String> = env::args().collect();
    let filename = arguments.get(1).map(String::as_str).unwrap_or("test.xt");

    let input_path = Path::new( FOLDER_NAME ).join(filename);
    let lines = read_lines(input_path);

    for line in &lines {
        for part in line.split("") {
            print!("{}", part.to_owned() + " ");
        }
        println!()
    }

    println!();

    for line in &lines {
        let mut sum = 0;
        for part in line.chars() {
            print!("{part}");
            sum += part.to_digit(10).unwrap() as i32;
        }
        println!(" = {sum} {sum}")
    }

    Ok(())
}
