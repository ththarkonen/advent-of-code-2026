
pub fn parse_lines( lines: &[String] ) -> ( String, usize, usize) {

    let seed = lines[0].split(" ").nth(1).unwrap().to_string();
    let start = lines[1].split(" ").nth(2).unwrap().parse::<usize>().unwrap();
    let length = lines[2].split(" ").nth(2).unwrap().parse::<usize>().unwrap();

    ( seed, start, length)
}

pub fn extend_seed( seed: &String, start: &usize, length: &usize) -> String {

    let extension_start = start;
    let extension_stop = start + length - 1;

    let mut relevant_seed = seed.clone();
    let mut relevant_length = seed.len();
    let mut current_pointer = 1 as usize;
    let mut relevant_part = "".to_string();

    while relevant_length < extension_stop + 1 {

        relevant_part = relevant_seed[0..current_pointer].to_string();
        relevant_seed = relevant_seed[1..].to_string();
        relevant_seed = relevant_seed + &relevant_part.chars().rev().collect::<String>();

        //println!("Step {}:", current_pointer);
        //println!("{}", relevant_seed);

        relevant_length = relevant_part.len() + current_pointer;
        current_pointer += 1;
    }

    let start_index = extension_start - current_pointer + 1;
    let stop_index = start_index + length;
    let password = relevant_part[start_index..stop_index].to_string();

    println!("{}", password);

    password
}

pub fn backward_parse_seed( seed: &String, start: &usize, length: &usize) -> String {

    let extension_start = 1000 + 449;
    let extension_stop = extension_start + length;

    let c = extension_start - seed.len();
    let n = -1.0 + (1.0 + 8.0*c as f64).sqrt();
    let mut inds: Vec<usize> = (extension_start..extension_stop).collect();

    let c = extension_start as f64 - seed.len() as f64;
    let n = (-0.5 + 0.5 * ( 1.0 + 8.0*c ).sqrt()).ceil() as usize;

    for ii in (1..n+1).rev() {
        inds = inds.into_iter().map(|ind| ind - ii).rev().collect();
        println!("{:?} {}", inds, ii);
    }

    "".to_string()
}