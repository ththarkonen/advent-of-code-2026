use std::{collections::HashSet, slice::Windows};
use itertools::Itertools;

fn compare_colors( repeating_pattern: &str, line: &str) -> bool {

    assert!( repeating_pattern.len() == line.len() );
    let n = line.len();

    let mut valid: bool = true;
    let mut proposal = repeating_pattern.chars();
    let mut truth = line.chars();

    for _ii in 0..n  {
        
        let current_ii = proposal.next().unwrap();
        let truth_ii = truth.next().unwrap();

        if truth_ii == '?' { continue };

        valid = current_ii == truth_ii;
        if !valid { return valid };
    }

    valid
}

pub fn compute_minimum_pattern_length( line: &String) -> usize {

    let n = line.len();
    let colors: HashSet<char> = line.chars().filter(|&c| c != '?').collect();
    let n_colors = colors.len();
    
    println!("{:?} {}", colors, n_colors);

    if n_colors == 0 || n_colors == 1 {
        return 1
    }

    for ii in 2..n+1 {

        let mut starting_pattern: String = line.chars().take(ii).collect();
        let wildcard_inds: Vec<usize> = starting_pattern.char_indices().filter_map(|(index, c)| (c == '?').then_some(index)).collect();

        if wildcard_inds.is_empty() {

            let n_repeats = ( n as f32 / ii as f32 ).ceil() as usize;
            let repeating_pattern = &starting_pattern.repeat(n_repeats)[0..n];

            let valid_pattern = compare_colors( repeating_pattern, line);

            if valid_pattern { return ii }
        } 

        for color_perm in colors.iter().permutations( wildcard_inds.len() ) {

            let mut counter = 0;
            
            for jj in &wildcard_inds {
                println!("{:?} {:?}", color_perm, colors);
                let range = jj .. &(jj + 1);
                starting_pattern.replace_range( range, &color_perm[counter].to_string());
                counter += 1;
            }

            let n_repeats = ( n as f32 / ii as f32 ).ceil() as usize;
            let repeating_pattern = &starting_pattern.repeat(n_repeats)[0..n];

            let valid_pattern = compare_colors( repeating_pattern, line);

            if valid_pattern { return ii }
        }
    }

    return n
}

pub fn compute_minimum_pattern_lengths( lines: &Vec<String>) -> Vec<usize> {

    let mut miniumum_pattern_lengths: Vec<usize> = [].to_vec();

    for line in lines {
        let minimum_pattern = compute_minimum_pattern_length( line );
        miniumum_pattern_lengths.push( minimum_pattern );
    }
    
    miniumum_pattern_lengths
}