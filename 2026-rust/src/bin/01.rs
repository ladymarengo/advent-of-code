use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = read_to_string("input/01.txt").unwrap();
    let mut ids = HashMap::new();
    input.lines().for_each(|line| {
        let id = line.parse::<u32>().unwrap();
        *ids.entry(id).or_insert(0) += 1;
    });

    let mut sorted_ids = ids.iter().collect::<Vec<(&u32, &u32)>>();
    sorted_ids.sort_by(|a, b| b.1.cmp(a.1));
    println!(
        "First answer is {}",
        sorted_ids[0].0 * sorted_ids[1].0 * sorted_ids[2].0
    );
    sorted_ids.reverse();
    println!(
        "Second answer is {}",
        sorted_ids[0].0 * sorted_ids[1].0 * sorted_ids[2].0
    );
}
