use std::{collections::{HashMap, HashSet}};

pub fn parse_distance_map( line: &str ) -> HashMap<char, HashMap<char, i32>> {

    let mut distance_map:HashMap<char, HashMap<char, i32>> = HashMap::new();

    let unique_characters: HashSet<char>  = line.chars().collect();

    for start in &unique_characters {

        let start_index = line.chars().position(|c| &c == start).unwrap();
        let temp_sequence = &line[start_index..];

        let distance_entry = distance_map.entry( *start ).or_default();
        distance_entry.entry( *start ).or_insert( unique_characters.len() as i32 );

        for stop in &unique_characters {
            if start == stop { continue }

            let stop_index = temp_sequence.chars().position(|c| &c == stop ).unwrap();
            distance_entry.entry( *stop ).or_insert( stop_index as i32 );
        }
    }

    distance_map
}

pub fn compute_traveled_distances( start_location: &str,
                                  program: &str,
                                  distance_map: &HashMap<char, HashMap<char, i32>>) -> ( i32, i32) {

    let mut total_distance = 0;

    let full_program = [ start_location, program].concat();
    let program_length = program.len() + 1;
    let mut color_counter: HashMap< char, i32> =  HashMap::new();

    for ii in 0..program_length - 1 {

        let current = full_program.chars().nth(ii).unwrap();
        let next = full_program.chars().nth(ii + 1).unwrap();

        let d_ii = distance_map.get( &current ).unwrap().get( &next ).unwrap();
        
        *color_counter.entry(current ).or_insert(0) += 1;
        total_distance += d_ii;
    }

    let next = full_program.chars().nth( program_length - 1 ).unwrap();
    *color_counter.entry(next ).or_insert(0) += 1;

    let total_long_distance = color_counter.values().copied()
                                  .fold( 0,| sum, count| sum + 6 * ( count - 1 )) + 19;

    ( total_distance, total_long_distance)
}