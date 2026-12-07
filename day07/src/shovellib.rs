use std::collections::{HashMap, HashSet};
use ndarray::{Array2};

fn parse_from( line: &String, nodes: &HashMap<String,(i32,i32)>) -> (String,(i32,i32)) {

    let contents = line.split(" ");
    let id = contents.clone().nth(0).unwrap().to_string();

    let reference_node_id = contents.clone().nth(4).unwrap();
    let d_ii_d_jj = contents.clone().nth(2).unwrap().split(",");
    let d_ii = d_ii_d_jj.clone().nth(0).unwrap().parse::<i32>().unwrap();
    let d_jj = d_ii_d_jj.clone().nth(1).unwrap().parse::<i32>().unwrap();

    let reference_ii = nodes.get( reference_node_id ).unwrap().0;
    let reference_jj = nodes.get( reference_node_id ).unwrap().1;

    let ii = reference_ii + d_ii;
    let jj = reference_jj + d_jj;
    let ii_jj = ( ii, jj);

    ( id, ii_jj)
}

fn parse_from_right( line: &String, nodes: &HashMap<String,(i32,i32)>) -> (String,(i32,i32)) {

    let contents = line.split(" ");
    let id = contents.clone().nth(4).unwrap().to_string();

    let reference_node_id = contents.clone().nth(0).unwrap();
    let d_ii_d_jj = contents.clone().nth(2).unwrap().split(",");
    let d_ii = d_ii_d_jj.clone().nth(0).unwrap().parse::<i32>().unwrap();
    let d_jj = d_ii_d_jj.clone().nth(1).unwrap().parse::<i32>().unwrap();

    let reference_ii = nodes.get( reference_node_id ).unwrap().0;
    let reference_jj = nodes.get( reference_node_id ).unwrap().1;

    let ii = reference_ii - d_ii;
    let jj = reference_jj - d_jj;
    let ii_jj = ( ii, jj);

    ( id, ii_jj)
}

fn parse_between( line: &String, nodes: &HashMap<String,(i32,i32)>) -> (String,(i32,i32)) {

    let contents = line.split(" ");
    let id = contents.clone().nth(0).unwrap().to_string();

    let reference_0_id = contents.clone().nth(3).unwrap();
    let reference_1_id = contents.clone().nth(5).unwrap();

    let ii_0 = nodes.get( reference_0_id ).unwrap().0;
    let jj_0 = nodes.get( reference_0_id ).unwrap().1;

    let ii_1 = nodes.get( reference_1_id ).unwrap().0;
    let jj_1 = nodes.get( reference_1_id ).unwrap().1;

    let ii = ( ii_1 + ii_0 ) / 2;
    let jj = ( jj_1 + jj_0 ) / 2;
    let ii_jj = ( ii, jj);

    ( id, ii_jj)
}

fn parse_between_middle( line: &String, nodes: &HashMap<String,(i32,i32)>) -> (String,(i32,i32)) {

    let contents = line.split(" ");
    let id = contents.clone().nth(3).unwrap().to_string();

    let reference_0_id = contents.clone().nth(0).unwrap();
    let reference_1_id = contents.clone().nth(5).unwrap();

    let ii_0 = nodes.get( reference_0_id ).unwrap().0;
    let jj_0 = nodes.get( reference_0_id ).unwrap().1;

    let ii_1 = nodes.get( reference_1_id ).unwrap().0;
    let jj_1 = nodes.get( reference_1_id ).unwrap().1;

    // wrong but should solve?
    let ii = ( ii_1 + ii_0 ) / 2;
    let jj = ( jj_1 + jj_0 ) / 2;
    let ii_jj = ( ii, jj);

    ( id, ii_jj)
}

fn parse_between_right( line: &String, nodes: &HashMap<String,(i32,i32)>) -> (String,(i32,i32)) {

    let contents = line.split(" ");
    let id = contents.clone().nth(5).unwrap().to_string();

    let reference_0_id = contents.clone().nth(0).unwrap();
    let reference_1_id = contents.clone().nth(3).unwrap();

    let ii_0 = nodes.get( reference_0_id ).unwrap().0;
    let jj_0 = nodes.get( reference_0_id ).unwrap().1;

    let ii_1 = nodes.get( reference_1_id ).unwrap().0;
    let jj_1 = nodes.get( reference_1_id ).unwrap().1;

    // wrong but should solve?
    let ii = ( ii_1 + ii_0 ) / 2;
    let jj = ( jj_1 + jj_0 ) / 2;
    let ii_jj = ( ii, jj);

    ( id, ii_jj)
}

pub fn parse_node_locations( lines: &[String] ) -> HashMap<String,(i32,i32)> {

    let mut nodes: HashMap<String,(i32,i32)> = HashMap::new();
    let mut unknown_nodes: Vec<String> = [].to_vec();
    let mut unknown_lines: Vec<String> = [].to_vec();

    for line in lines {

        let contents = line.split(" ");
        let node_id = contents.clone().nth(0).unwrap().to_string();
        
        if !line.contains("at") {
            unknown_nodes.push( node_id );
            unknown_lines.push( line.clone() );
            continue 
        };

        let node_ii_jj = contents.clone().nth(3).unwrap().split(",");
        let node_ii = node_ii_jj.clone().nth(0).unwrap().parse::<i32>().unwrap();
        let node_jj = node_ii_jj.clone().nth(1).unwrap().parse::<i32>().unwrap();

        let node_location = ( node_ii, node_jj);
        nodes.insert( node_id, node_location);

        println!("{:?}", nodes);
        println!("{:?}", unknown_nodes);
    }

    while !nodes.contains_key("SHOVEL") {

        let mut next_unknown_lines: Vec<String> = [].to_vec();
        let n_nodes = nodes.clone().len();

        for line in lines {

            let contents = line.split(" ");
            let node_id = contents.clone().nth(0).unwrap().to_string();

            let mut can_parse_from = false;
            let mut can_parse_from_right = false;
            let mut can_parse_between = false;
            let mut can_parse_between_middle = false;
            let mut can_parse_between_right = false;

            if line.contains("from"){
                let target_node = contents.clone().nth(4).unwrap();
                can_parse_from = nodes.contains_key( target_node );
                can_parse_from_right = nodes.contains_key( &node_id ) && !nodes.contains_key( target_node );
            }

            if line.contains("between"){
                let target_node_1 = contents.clone().nth(3).unwrap();
                let target_node_2 = contents.clone().nth(5).unwrap();

                can_parse_between = nodes.contains_key( target_node_1 ) && nodes.contains_key( target_node_2 );
                can_parse_between_middle = nodes.contains_key( &node_id ) && nodes.contains_key( target_node_2 ) && !nodes.contains_key( target_node_1 );
                can_parse_between_right = nodes.contains_key( &node_id ) && nodes.contains_key( target_node_1 ) && !nodes.contains_key( target_node_2 );
            }

            if can_parse_from {
                let ( node_id, node_ii_jj) = parse_from( line, &nodes);
                nodes.insert( node_id, node_ii_jj);
                continue;
            }

            if can_parse_from_right {
                let ( node_id, node_ii_jj) = parse_from_right( line, &nodes);
                nodes.insert( node_id, node_ii_jj);
                println!("{:?}", [can_parse_from_right]);
                continue;
            }

            if can_parse_between {
                let ( node_id, node_ii_jj) = parse_between( line, &nodes);
                nodes.insert( node_id, node_ii_jj);
                continue;
            }

            if can_parse_between_middle {
                let ( node_id, node_ii_jj) = parse_between_middle( line, &nodes);
                nodes.insert( node_id, node_ii_jj);
                println!("{:?}", [can_parse_between, can_parse_between_middle, can_parse_between_right]);
                continue;
            }

            if can_parse_between_right {
                let ( node_id, node_ii_jj) = parse_between_right( line, &nodes);
                nodes.insert( node_id, node_ii_jj);
                println!("{:?}", [can_parse_between, can_parse_between_middle, can_parse_between_right]);
                continue;
            }

            next_unknown_lines.push( line.clone() );

            //print!("{:?}", [can_parse_between_middle])
        }

        if( n_nodes == nodes.len() ){ break }
        unknown_lines = next_unknown_lines.clone();
        println!("{}", unknown_lines.len());
    }

    nodes
}

pub fn parse_matrix_solve( lines: &[String] ) -> HashMap<String,(i32,i32)> {

    let mut nodes: HashMap<String,(i32,i32)> = HashMap::new();
    let mut node_ids:HashSet<String> = HashSet::new();
    let mut node_indices:HashMap<String,usize> = HashMap::new();

    for line in lines {

        let contents = line.split(" ");
        let node_id = contents.clone().nth(0).unwrap().to_string();
        
        if !line.contains("at") {
            node_ids.insert( node_id );
        };
        
        if !line.contains("from") {

            let node_id_1 = contents.clone().nth(4).unwrap().to_string();

            node_ids.insert( node_id );
            node_ids.insert( node_id_1 );
        };
        
        if !line.contains("between") {

            let node_id_1 = contents.clone().nth(3).unwrap().to_string();
            let node_id_2 = contents.clone().nth(5).unwrap().to_string();

            node_ids.insert( node_id );
            node_ids.insert( node_id_1 );
            node_ids.insert( node_id_2 );
        };
    }

    let index = 0;
    for id in node_ids {
        node_indices.insert( id, index);
        index += 1;
    }

    let n_rows = lines.len();
    let n_cols = node_ids.len();
    let dims = ( n_rows, n_cols);
    let dims_b = ( n_rows, 1);

    let mut system_ii = Array2::<i32>::zeros( dims );
    let mut system_ii = Array2::<i32>::zeros( dims );

    let b_ii = Array2::<i32>::zeros( dims_b );
    let b_jj = Array2::<i32>::zeros( dims_b );

    

    nodes
}