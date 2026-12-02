use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = read_to_string("input/02.txt").unwrap();
    let waypoints: HashMap<char, i8> = "roygbv"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as i8))
        .collect();

    let mut position: usize = 0;
    let mut current = 'r';
    for waypoint in input.chars() {
        let mut distance = waypoints[&waypoint] - waypoints[&current];
        if distance <= 0 {
            distance = 6 + distance;
        }
        position += distance as usize;
        current = waypoint;
    }
    println!("First answer is {position}");

    let mut new_instructions = HashMap::new();
    input.chars().for_each(|c| {
        *new_instructions.entry(c).or_insert(0) += 1;
    });
    let mut position: usize = 0;
    let mut current = 'r';
    while !new_instructions.is_empty() {
        let distances = new_instructions
            .keys()
            .map(|color| {
                let mut distance = waypoints[color] - waypoints[&current];
                if distance <= 0 {
                    distance = 6 + distance;
                }
                (*color, distance)
            })
            .collect::<Vec<(char, i8)>>();
        // dbg!(&distances);
        let (color, distance) = distances.iter().max_by_key(|x| x.1).unwrap();
        position += *distance as usize + (new_instructions[color] - 1) * 6;
        new_instructions.remove(color);
        current = *color;
    }
    println!("Second answer is {position}");
}
