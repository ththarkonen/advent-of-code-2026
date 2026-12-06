use std::collections::{HashMap, HashSet};
use itertools::Itertools;
use ndarray::{Array1, Array2, Axis};
use ndarray_linalg::{LeastSquaresSvd};

pub fn parse_lights( lines: &Vec<String>) -> HashMap<i32,HashSet<i32>> {

    let mut connections = HashMap::new();

    for line in lines {

        let start_stops: Vec<&str> = line.split("-").collect();

        let start = start_stops[0].parse::<i32>().unwrap();
        let stops: HashSet<i32> = start_stops[1].split(",").map(|c| c.parse::<i32>().unwrap()).collect();

        let connection = connections.entry(start ).or_insert( stops.to_owned() );
        connection.extend( stops.to_owned() );

        for stop in stops {
            let connection = connections.entry(stop ).or_default();
            connection.insert( start );
        }

    }

    connections
}

fn parse_corners( connections: &HashMap<i32,HashSet<i32>>) -> Vec<i32> {

    let mut corners: Vec<i32> = [].to_vec();

    for connection in connections.iter() {
        if connection.1.len() != 2 { continue };
        corners.push( *connection.0 );
    }

    corners
}

fn find_locations( start: i32, n_steps: usize, connections: &HashMap<i32,HashSet<i32>>) -> HashSet<i32> {

    let mut current_locations: HashSet<i32> = [start].into_iter().collect();
    let mut visited: HashSet<i32> = [start].into_iter().collect();

    for _ii in 0..n_steps {

        let mut next_locations: HashSet<i32> = HashSet::new();

        for current in &current_locations {

            let locations_ii = connections.get( current ).unwrap();

            for next_ii in locations_ii {
                if visited.contains( next_ii ) { continue };
                next_locations.insert( *next_ii );
                visited.insert( *next_ii );
            }
        }

        current_locations = next_locations.clone();
    }

    current_locations
}

pub fn find_id_distance( start: i32, target_id: i32, connections: &HashMap<i32,HashSet<i32>>) -> usize {

    let mut current_locations: HashSet<i32> = [start].into_iter().collect();
    let mut visited: HashSet<i32> = [start].into_iter().collect();

    for ii in 0..connections.len() {

        let mut next_locations: HashSet<i32> = HashSet::new();

        for current in &current_locations {

            let locations_ii = connections.get( current ).unwrap();

            for next_ii in locations_ii {
                if *next_ii == target_id { return ii + 1 };
                if visited.contains( next_ii ) { continue };
                
                next_locations.insert( *next_ii );
                visited.insert( *next_ii );
            }
        }

        current_locations = next_locations.clone();
    }

    0
}

pub fn find_center( connections: &HashMap<i32,HashSet<i32>> ) -> i32 {

    let corners = parse_corners( connections );
    let edge_length = connections.len();
    let n_steps = ((edge_length as f64).sqrt() - 1_f64) as usize;

    let mut locations: Vec<HashSet<i32>> = [].to_vec();

    for corner in corners {

        let locations_ii = find_locations( corner, n_steps, connections);
        locations.push( locations_ii );
    }

    let center = locations
                                .into_iter()
                                .reduce(|a, b| a.intersection(&b).copied().collect())
                                .unwrap();

    let center_ids: Vec<&i32> = center.iter().collect();
    *center_ids[0]
}

pub fn find_id_location( target_id: i32, connections: &HashMap<i32,HashSet<i32>>) -> (i32,i32) {

    let mut d = [].to_vec();

    for start_id in [1,2,3] {
        let d_ii = find_id_distance( start_id, target_id, connections) as f64;
        d.push(d_ii);
    }

    let sign_permutations = (0..6)
                                                .map(|_| [-1 as f64,1 as f64].iter() ).multi_cartesian_product();

    for signs in sign_permutations {

        let dims = (3,2);
        let references = [ 47.0, 30.0, 29.0, 59.0, 56.0, 35.0].to_vec();

        let S = Array2::from_shape_vec( dims, signs).unwrap();
        let A = Array2::<f64>::ones( dims );
        let L = Array2::from_shape_vec( dims, references.clone()).unwrap();
        
        let A_S = &A * &S;
        let L_S = &L * &S;
        let b = Array1::from_vec( d.clone() ) + L_S.sum_axis(Axis(1));

        let x = A_S.least_squares(&b);

        match x {
            Ok(x) => {

                let tol = 1e-4;
                let rounded = x.solution.mapv(f64::round);

                if !(&x.solution - &rounded).iter().all(|v| v.abs() < tol) {
                    continue;
                }

                // Verify that A * x = b
                if !(&A_S.dot(&rounded) - b).iter().all(|v| v.abs() < tol) {
                    continue;
                }

                print!("{} ", (x.solution[0] - references[0]).abs().round() + (x.solution[1] - references[1]).abs().round());
                print!("{} ", (x.solution[0] - references[2]).abs().round() + (x.solution[1] - references[3]).abs().round());
                print!("{} ", (x.solution[0] - references[4]).abs().round() + (x.solution[1] - references[5]).abs().round());

                println!("Solution: {:?}", x.solution);

            }
            Err(_e) => {
                
            }
        }
    }

    (0,0)
}

fn relative_location( target: i32, c0: i32, c1: i32, n: i32, connections: &HashMap<i32, HashSet<i32>> ) -> (i32, i32) {

    let d0 = find_id_distance(c0, target, connections) as i32;
    let d1 = find_id_distance(c1, target, connections) as i32;

    let x = (d0 - d1 + n) / 2;
    let y =  (d0 + d1 - n) / 2;

    ( x, y)
}

pub fn compute_location( target: &i32 ,references: &Vec<(i32,(i32,i32))>, connections: &HashMap<i32,HashSet<i32>> ) -> ( i32, i32) {

    let corners = parse_corners( connections );
    
    let n_elements = connections.len();
    let n = ((n_elements as f64).sqrt() ) as i32 - 1;

    for corner_top_left in &corners {
        for corner_top_right in &corners {
            if corner_top_left == corner_top_right { continue };

            let (x, y) = relative_location( references[0].0, *corner_top_left, *corner_top_right, n, connections);

            let dx = references[0].1.0 - x;
            let dy = references[0].1.1 - y;

            let mut valid_orientation = true;

            for reference in references {

                let ( rel_x, rel_y) = relative_location( reference.0, *corner_top_left, *corner_top_right, n, connections);

                let true_x = reference.1.0;
                let true_y = reference.1.1;

                let valid_x = rel_x + dx == true_x;
                let valid_y = rel_y + dy == true_y;

                valid_orientation = valid_orientation && valid_x && valid_y;
            }

            if !valid_orientation { continue }

            let (x, y) = relative_location( *target, *corner_top_left, *corner_top_right, n, connections);
            return (x + dx, y + dy);
        }
    }

    (0,0)
}