use std::collections::HashMap;
use crate::helpers::read_lines;

pub fn part_one() {
    println!("----- DAY ONE - PART 1 -----");
    let inputs = read_lines("./src/data/01_01_real.txt");
    let mut map: HashMap<i32, i32> = HashMap::new();
    for id in inputs {
        let int_id = id.parse::<i32>().unwrap();
        let amount = map.entry(int_id).or_insert(0);
        *amount += 1;
    }
    let maximum_1 = *map.iter().max_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    map.remove(&maximum_1);
    let maximum_2 = *map.iter().max_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    map.remove(&maximum_2);
    let maximum_3 = *map.iter().max_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    println!("{} * {} * {} = {}", maximum_1, maximum_2, maximum_3, maximum_1*maximum_2*maximum_3);
}

pub fn part_two() {
    println!("----- DAY ONE - PART 2 -----");
    let inputs = read_lines("./src/data/01_01_real.txt");
    let mut map: HashMap<i32, i32> = HashMap::new();
    for id in inputs {
        let int_id = id.parse::<i32>().unwrap();
        let amount = map.entry(int_id).or_insert(0);
        *amount += 1;
    }
    let maximum_1 = *map.iter().min_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    map.remove(&maximum_1);
    let maximum_2 = *map.iter().min_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    map.remove(&maximum_2);
    let maximum_3 = *map.iter().min_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
    println!("{} * {} * {} = {}", maximum_1, maximum_2, maximum_3, maximum_1*maximum_2*maximum_3);
}