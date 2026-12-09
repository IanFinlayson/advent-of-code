use std::io;
use std::collections::HashMap;

#[derive(Debug)]
enum Direction {
    Exact(i32, i32),
    Relative(String, i32, i32),
    Between(String, String)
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
                    let a = parts[3].to_string();
                    let b = parts[5].to_string();
                    locations.insert(String::from(parts[0]), Direction::Between(a, b));
                } else {
                    let other = parts[4].to_string();
                    let nums: Vec<&str> = parts[2].split(",").collect();
                    locations.insert(String::from(parts[0]), Direction::Relative(other, atoi(nums[0]), atoi(nums[1])));
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    locations
}


// find a places coordinates, recursively
fn find(dest: &str, locations: &HashMap<String, Direction>) -> (i32, i32) {
    let dir = locations.get(dest).expect("all strings will be found");

    match dir {
        Direction::Exact(x, y) => {
            return (*x, *y);
        },

        Direction::Relative(other, dx, dy) => {
            let (ox, oy) = find(other, locations);
            return (ox + dx, oy + dy);
        },

        Direction::Between(a, b) => {
            let (ax, ay) = find(a, locations);
            let (bx, by) = find(b, locations);
            return ((ax + bx) / 2, (ay + by) / 2);
        }
    }
}


fn main() {
    let locations = read_input();
    let (x, y) = find("SHOVEL", &locations);
    println!("{x},{y}");
}




