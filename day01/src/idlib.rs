
use std::collections::HashMap;

pub fn counts_ids( lines: &[String] ) -> HashMap<i32,i32> {

    let mut ids = HashMap::new();

    for line in lines {

        let id: i32 = line.parse::<i32>().unwrap();
        *ids.entry( id ).or_insert(0) += 1;
    }

    ids
}