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

fn read_input() -> HashMap<String, Direction> {
    let mut locations = HashMap::new();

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
                    locations.insert(String::from(parts[0]), Direction::Exact(atoi(nums[0]), atoi(nums[1])));
                } else if parts[2] == "between" {
                    let a = parts[0];
                    let b = parts[3];
                    let c = parts[5];
                    locations.insert(String::from(a), Direction::Between(String::from(b), String::from(c)));

                    // now we put in two "double" directions too!
                    locations.insert(String::from(b), Direction::Double(String::from(c), String::from(a)));
                    locations.insert(String::from(c), Direction::Double(String::from(b), String::from(a)));
                } else {
                    let a = parts[0];
                    let b = parts[4];
                    let nums: Vec<&str> = parts[2].split(",").collect();
                    // put in both directions here
                    locations.insert(String::from(a), Direction::Relative(String::from(b), atoi(nums[0]), atoi(nums[1])));
                    locations.insert(String::from(b), Direction::Relative(String::from(a), -1 * atoi(nums[0]), -1 * atoi(nums[1])));
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    locations
}

// find a place's coordinates, recursively
fn find(dest: &str, locations: &mut HashMap<String, Direction>) -> (i32, i32) {
    let dir = locations.get(dest).expect("all strings will be found").clone();

    println!("Looing for {dest}");

    let (herex, herey) = match dir {
        Direction::Exact(x, y) => return (x, y),

        Direction::Relative(other, dx, dy) => {
            let (ox, oy) = find(&other, locations);
            (ox + dx, oy + dy)
        }

        Direction::Between(a, b) => {
            let (ax, ay) = find(&a, locations);
            let (bx, by) = find(&b, locations);
            ((ax + bx) / 2, (ay + by) / 2)
        }

        Direction::Double(a, b) => {
            let (ax, ay) = find(&a, locations);
            let (bx, by) = find(&b, locations);

            // we are the dx/dy of a to b, applied to b
            let dx = ax - bx;
            let dy = ay - by;
            (bx + dx, by + dy)
        }
    };

    // memoize it for next time
    locations.insert(String::from(dest), Direction::Exact(herex, herey));
    (herex, herey)
}


fn main() {
    let mut locations = read_input();
    let (x, y) = find("X", &mut locations);
    println!("{x},{y}");
}




