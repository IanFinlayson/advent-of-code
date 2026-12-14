use std::io;
use std::collections::HashMap;

#[derive(Debug)]
#[derive(Clone)]
enum Direction {
    Exact(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
    Double(String, String)
}

// parses a number to a i32 even if it has leading +
fn atoi(s: &str) -> i32 {
    let s = String::from(s);

    if s.contains("+") {
        s.get(1..).expect("invalid num").trim().parse().expect("invalid num")
    } else {
        s.trim().parse().expect("invalid num")
    }
}

fn read_input() -> Vec<(String, Direction)> {
    let mut locations = Vec::new();

    loop {
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(size) => {
                if size == 0 {
                    break;
                }

                // break the line into parts
                let parts: Vec<&str> = line.trim().split_whitespace().collect();

                // parse it into the enum value
                if parts[2] == "at" {
                    let nums: Vec<&str> = parts[3].split(",").collect();
                    locations.push((String::from(parts[0]), Direction::Exact(atoi(nums[0]), atoi(nums[1]))));
                } else if parts[2] == "between" {
                    let a = parts[0];
                    let b = parts[3];
                    let c = parts[5];
                    locations.push((String::from(a), Direction::Between(String::from(b), String::from(c))));

                    // now we put in two "double" directions too!
                    locations.push((String::from(b), Direction::Double(String::from(c), String::from(a))));
                    locations.push((String::from(c), Direction::Double(String::from(b), String::from(a))));
                } else {
                    let a = parts[0];
                    let b = parts[4];
                    let nums: Vec<&str> = parts[2].split(",").collect();
                    // put in both directions here
                    locations.push((String::from(a), Direction::Relative(String::from(b), atoi(nums[0]), atoi(nums[1]))));
                    locations.push((String::from(b), Direction::Relative(String::from(a), -1 * atoi(nums[0]), -1 * atoi(nums[1]))));
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    locations
}

// go through the directions and see what we can find
fn churn(locations: Vec<(String, Direction)>) {
    // keep track of what we know
    let mut known: HashMap<String, (i32, i32)> = HashMap::new();

    // we do this until a pass yields no changes
    let mut change = true;
    let mut pass = 1;

    while change {
        change = false;
        println!("Pass {pass}:");
        for (place, direction) in &locations {
            // skip places we already know about
            if known.contains_key(place) {
                continue;
            }

            // peep this direction
            match direction {
                Direction::Exact(x, y) => {
                    println!("    Adding info for {place}");
                    known.insert(place.to_string(), (*x, *y));
                    change = true;
                }

                Direction::Relative(other, dx, dy) => {
                    if known.contains_key(other) {
                        let (ox, oy) = known.get(other).expect("..");
                        println!("    Adding info for {place}");
                        known.insert(place.to_string(), (ox + dx, oy + dy));
                        change = true;
                    }
                }

                Direction::Between(a, b) => {
                    if known.contains_key(a) && known.contains_key(b) {
                        let (ax, ay) = known.get(a).expect("..");
                        let (bx, by) = known.get(b).expect("..");
                        println!("    Adding info for {place}");
                        known.insert(place.to_string(), ((ax + bx) / 2, (ay + by) / 2));
                        change = true;
                    }
                }

                Direction::Double(a, b) => {
                    if known.contains_key(a) && known.contains_key(b) {
                        let (ax, ay) = known.get(a).expect("..");
                        let (bx, by) = known.get(b).expect("..");

                        // we are the dx/dy of a to b, applied to b
                        let dx = ax - bx;
                        let dy = ay - by;
                        println!("    Adding info for {place}");
                        known.insert(place.to_string(), (bx + dx, by + dy));
                        change = true;
                    }
                }
            }
        }

        pass += 1;
    }
}


fn main() {
    let locations = read_input();
    churn(locations);
    println!("Done churning!");
}



