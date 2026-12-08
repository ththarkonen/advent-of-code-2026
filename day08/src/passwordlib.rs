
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

        relevant_length = relevant_part.len() + current_pointer;
        current_pointer += 1;
    }

    let start_index = extension_start - current_pointer + 1;
    let stop_index = start_index + length;
    let password = relevant_part[start_index..stop_index].to_string();

    password
}

fn previous_index( index: &usize, seed_len: &usize, ) -> usize {
    if index < seed_len { return *index };

    let c = (index - seed_len) as f64;
    let n_iterations_float = -0.5 + 0.5 * ( 1.0 + 8.0 * c ).sqrt();
    let n_iterations = n_iterations_float.floor() as usize;

    let start_index = n_iterations * ( n_iterations + 1 ) / 2;
    let offset = index - seed_len - start_index;

    let result = 2 * n_iterations - offset;
    previous_index(&result, seed_len)
}

pub fn backward_seed( seed: &String, start: &usize, length: &usize, offset: &usize) -> String {

    let extension_start = offset + start - 1;
    let extension_stop = extension_start + length;

    let seed_len = seed.len();
    let password_inds: Vec<usize> = (extension_start..extension_stop).collect();

    let seed_inds: Vec<usize> = password_inds.into_iter().map(|ind|  previous_index( &ind, &seed_len) ).collect();
    let password: String = seed_inds
                           .iter()
                           .map(|&ii| seed.chars().nth(ii).unwrap() )
                           .collect();

    password
}