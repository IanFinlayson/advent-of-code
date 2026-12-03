use std::io;
use std::collections::HashMap;

fn read_data() -> Vec<u32> {
    let mut ids = Vec::new();
    let mut input = String::new();
    loop {
        input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(size) => {
                if size == 0 {
                    break;
                } else {
                    let number: u32 = input
                        .trim()
                        .parse()
                        .expect("Please enter a valid integer");
                    ids.push(number);
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    ids
}

fn find_unmode(ids: &Vec<u32>) -> u32 {
    let mut table: HashMap<u32, u32>  = HashMap::new();
    
    for id in ids {
        match table.get(id) {
            Some(count) => table.insert(*id, count + 1),
            None => table.insert(*id, 1)
        };
    }

    let mut min = u32::MAX;
    let mut unmode = 0;
    for (id, count) in &table {
        if *count < min {
            min = *count;
            unmode = *id;
        }
    }

    unmode
}

fn main() {
    let mut ids = read_data();
    let mut product = 1;

    // find the top three many items and times it in
    for _ in 0..3 {
        let mode = find_unmode(&ids);
        product *= mode;

        // remove the mode
        ids.retain(|&x| x != mode);
    }

    println!("{product}");
}

