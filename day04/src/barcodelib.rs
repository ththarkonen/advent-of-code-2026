use std::{collections::HashSet};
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

    if n_colors == 0 || n_colors == 1 { return 1 }

    for ii in 2..n+1 {

        let mut starting_pattern: String = line.chars().take(ii).collect();
        let wildcard_inds: Vec<usize> = starting_pattern.char_indices().filter_map(|(index, c)| (c == '?').then_some(index)).collect();

        if wildcard_inds.is_empty() {

            let n_repeats = ( n as f32 / ii as f32 ).ceil() as usize;
            let repeating_pattern = &starting_pattern.repeat(n_repeats)[0..n];

            let valid_pattern = compare_colors( repeating_pattern, line);

            if valid_pattern { return ii }
        }

        let n_wildcards = wildcard_inds.len();
        let color_permutations = (0..n_wildcards)
                                                .map(|_| colors.iter() ).multi_cartesian_product();

        for color_perm in color_permutations {

            let mut counter = 0;
            
            for jj in &wildcard_inds {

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

pub fn compute_minimum_length_eff( line: &String) -> usize {

    let n = line.len();
    let colors: HashSet<char> = line.chars().filter(|&c| c != '?').collect();
    let n_colors = colors.len();

    if n_colors == 0 || n_colors == 1 {
        return 1
    }

    for ii in 2..n {

        let mut valid = true;
        let mut repeating_pattern: Vec<char> = [].to_vec();

        for _jj in 0..ii {
            repeating_pattern.push('?');
        }

        for jj in 0..n {
            
            let c_jj = line.chars().nth(jj).unwrap();
            if c_jj == '?' { continue };

            let pattern_index = jj % ii;
            if repeating_pattern[ pattern_index ] == '?' {
                repeating_pattern[ pattern_index ] = c_jj;
            }

            if repeating_pattern[ pattern_index ] != c_jj {
                valid = false;
                break;
            }
        }

        if valid { return ii }
    }

    n
}

pub fn compute_minimum_pattern_lengths( lines: &Vec<String>) -> Vec<usize> {

    let mut miniumum_pattern_lengths: Vec<usize> = [].to_vec();

    for line in lines {
        let minimum_pattern = compute_minimum_pattern_length( line );
        miniumum_pattern_lengths.push( minimum_pattern );
    }
    
    miniumum_pattern_lengths
}