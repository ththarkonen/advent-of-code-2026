use std::collections::{HashSet};

pub fn parse_operations( lines: &[String] ) -> HashSet<( &str, i32, i32)> {

    let input = lines[0].split(" ");
    let mut operations: HashSet<(&str,i32,i32)> = HashSet::new();

    for op in input {

        if op.contains("bksp") {
            let value = ("bksp", 0, 0);
            operations.insert( value );
            continue;
        };

        if op.contains("oct") {
            let value = ("oct", 0, 0);
            operations.insert( value );
            continue;
        }

        if op.contains("*") {

            let num = op.chars().rev().nth(1).unwrap().to_digit(10).unwrap() as i32;
            let value = ("*", num, 0);
            operations.insert( value );
            continue;
        }

        if op.contains("/") {

            let num = op.chars().rev().nth(1).unwrap().to_digit(10).unwrap() as i32;
            let value = ("/", num, 0);
            operations.insert( value );
            continue;
        }

        if op.contains("->") {

            let num1 = op.chars().nth(1).unwrap().to_digit(10).unwrap() as i32;
            let num2 = op.chars().rev().nth(1).unwrap().to_digit(10).unwrap() as i32;
            let value = ("->", num1, num2);
            operations.insert( value );
            continue;
        }

        let num = op.chars().nth(1).unwrap().to_digit(10).unwrap() as i32;
        let value = ("append", num, 0);
        operations.insert( value );
        continue;

    }

    operations
}

fn arrow( value: &i32, target: &i32, replacement: &i32) -> i32 {

    let mut result = 0;
    let mut multiplier = 1;
    let mut current_value = *value;

    if current_value == 0 {
        if *target == 0 { return *replacement }
        return 0;
    }

    while current_value > 0 {

        let current_digit = current_value % 10;
        let mut new_digit = current_digit;

        if current_digit == *target {
            new_digit = *replacement;
        }

        result += new_digit * multiplier;
        current_value /= 10;
        multiplier *= 10;

    }

    result
}

pub fn operate( state: i32, operation: (&str,i32,i32)) -> i32 {

    let op = operation.0;
    let num1 = operation.1;
    let num2 = operation.2;

    if op == "append" {
        return 10 * state + num1;
    }

    if op == "*" {
        return num1 * state;
    }

    if op == "/" {
        return state / num1;
    }

    if op == "->" {
        return arrow( &state, &num1, &num2);
    }

    if op == "oct" {
        let octal_str = format!("{:o}", state);
        return octal_str.parse::<i32>().unwrap();
    }

    if op == "bksp" {
        return state / 10;
    }

    state
}

pub fn n_operations( n: &i32, operations: &HashSet<( &str, i32, i32)> ) -> HashSet<i32> {

    let mut current_states: HashSet<i32> = HashSet::new();
    current_states.insert(0);

    let mut all_states: Vec<HashSet<i32>> = [ current_states.clone() ].to_vec();

    for _ii in 0..*n {

        let mut next_states: HashSet<i32> = HashSet::new();

        for state in &current_states {
            for op in operations {

                let next_state = operate( *state, *op);
                next_states.insert( next_state );
            }
        }

        current_states = next_states.clone();
        all_states.push( next_states.clone() );
    }

    let flat_states: HashSet<i32> = all_states.into_iter().flatten().collect();
    flat_states
}

pub fn max_operations( operations: &HashSet<( &str, i32, i32)> ) -> HashSet<i32> {

    let mut current_states: HashSet<i32> = HashSet::new();
    current_states.insert(0);
    
    let mut all_states: Vec<HashSet<i32>> = [ current_states.clone() ].to_vec();

    loop {

        let mut next_states: HashSet<i32> = HashSet::new();

        for state in &current_states {
            for op in operations {

                let mut next_state = operate( *state, *op);
                if next_state > 9999 { next_state = *state };
                next_states.insert( next_state );
            }
        }

        let state_intersection: HashSet<i32> = current_states.intersection( &next_states ).copied().collect();

        current_states = next_states.clone();
        all_states.push( next_states.clone() );
        
        if state_intersection.len() == current_states.len() { break }
    }

    let flat_states: HashSet<i32> = all_states.into_iter().flatten().collect();
    flat_states
}