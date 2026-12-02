use std::collections::HashMap;

fn get_distance(input: &str) -> i32 {
    let order = HashMap::from([
        ("r", 1),
        ("o", 2),
        ("y", 3),
        ("g", 4),
        ("b", 5),
        ("v", 6),
    ]);
    let mut current_pos = "r";
    let mut distance = 0;

    let waypoints: Vec<&str> = input.split("").collect();
    for waypoint in waypoints {
        if waypoint.len() < 1 {
            continue;
        }
        let current_waypoint = order.get(current_pos).unwrap();
        let next_waypoint = order.get(waypoint).unwrap();
        let mut diff = next_waypoint - current_waypoint;
        if diff < 1 {
            diff += 6;
        }
        distance += diff;
        current_pos = waypoint;
    }
    distance
}

pub fn part_one() {
    let input = "boborroboovbrvbyyvorbbbboyoobrvrovyrrvyryoyrbooyyyvbyyorvyboyovroyvoroyyoyrvbbyyvooybyrvbobrbobvbyrbbbyyyoovyrbryoyrrovbbvybbyobryovybovryobryoyryyyyyvyyyvrbbyyobvyoyvyyyvyybbrrryybrvvbyyrrrybvbybobyyryybyyyorvryobrbryvrorrovvbrorooyrroybyrbobbyrbrbbyybvobyrybyobbbryyorbyobbbbbbvorrbrrrvryvybrybbrrbbrrryoyryorrrbrvrrybrbyorrooborrryobryvybryyroyoybyyoboboryryobvyroybyvyyorryroyyyyyrobryoyvyoovroryoooyyrooobbvyrvyyborbyyyorrorbobbovbroyyyryvbryboyoyyyoovrbrrvbyyrorvrbyyyvoyybryoybbrovyryyvobybryovyrrryyvrrbryyybbyyrroyvroboybyryboyyoryyrbyvbrvbybryboryvybvyyvooyrryyyvvyrbyoyrbyobryvbyoybvbbyrrrybovbbrybrrvybvbvorrooborbbobyrryvyvbbyyvbrbrboyrovbyyrbbryobroyyyobrvyvvyovyryrbrovvyyoyybyooryvobborbvoybyybyoyovrbyryyrrobybbyooryvoyyooyoryryoyoryyyyyrrobyvyoyyorvrobyyrvyoyooyyyrvobyyvrbbovvoyrboybbyyyyrryyorobyyrbrrbbbrrbbvybovrooyryvyoryoybryvryyboovryorobrrvyboyrovbobyyrvrobryvbyryybooorryvybvybvobyrbryrryyrby";
    println!("{}", get_distance(input));
}

pub fn part_two() {
    let mut new_map: HashMap<&str, i32> = HashMap::from([
        ("r", 0),
        ("o", 0),
        ("y", 0),
        ("g", 0),
        ("b", 0),
        ("v", 0),
    ]);
    let input = "boborroboovbrvbyyvorbbbboyoobrvrovyrrvyryoyrbooyyyvbyyorvyboyovroyvoroyyoyrvbbyyvooybyrvbobrbobvbyrbbbyyyoovyrbryoyrrovbbvybbyobryovybovryobryoyryyyyyvyyyvrbbyyobvyoyvyyyvyybbrrryybrvvbyyrrrybvbybobyyryybyyyorvryobrbryvrorrovvbrorooyrroybyrbobbyrbrbbyybvobyrybyobbbryyorbyobbbbbbvorrbrrrvryvybrybbrrbbrrryoyryorrrbrvrrybrbyorrooborrryobryvybryyroyoybyyoboboryryobvyroybyvyyorryroyyyyyrobryoyvyoovroryoooyyrooobbvyrvyyborbyyyorrorbobbovbroyyyryvbryboyoyyyoovrbrrvbyyrorvrbyyyvoyybryoybbrovyryyvobybryovyrrryyvrrbryyybbyyrroyvroboybyryboyyoryyrbyvbrvbybryboryvybvyyvooyrryyyvvyrbyoyrbyobryvbyoybvbbyrrrybovbbrybrrvybvbvorrooborbbobyrryvyvbbyyvbrbrboyrovbyyrbbryobroyyyobrvyvvyovyryrbrovvyyoyybyooryvobborbvoybyybyoyovrbyryyrrobybbyooryvoyyooyoryryoyoryyyyyrrobyvyoyyorvrobyyrvyoyooyyyrvobyyvrbbovvoyrboybbyyyyrryyorobyyrbrrbbbrrbbvybovrooyryvyoryoybryvryyboovryorobrrvyboyrovbobyyrvrobryvbyryybooorryvybvybvobyrbryrryyrby";
    let waypoints: Vec<&str> = input.split("").collect();
    for waypoint in waypoints {
        if waypoint.len() < 1 {
            continue;
        }
        let amount = new_map.entry(waypoint).or_insert(0);
        *amount += 1;
    }
    let mut new_str: Vec<&str> = Vec::new();
    for char in ["r", "v", "b", "g", "y", "o"] {
        let max = *new_map.get(char).unwrap();
        for _ in 1..=max {
            new_str.push(char);
        }
    }
    let output = new_str.join("");
    println!("{}", output);
    println!("{}", get_distance(output.as_str()));
}