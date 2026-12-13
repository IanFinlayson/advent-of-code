use std::io;

struct Schema {
    seed: String,
    start: usize,
    length: usize
}

fn read_input() -> Schema {
    // there's surely a better way to do this!!!!!!!
    let mut line1 = String::new();
    io::stdin().read_line(&mut line1).expect("!");
    let line1: Vec<&str> = line1.split_whitespace().collect();

    let mut line2 = String::new();
    io::stdin().read_line(&mut line2).expect("!");
    let line2: Vec<&str> = line2.split_whitespace().collect();

    let mut line3 = String::new();
    io::stdin().read_line(&mut line3).expect("!");
    let line3: Vec<&str> = line3.split_whitespace().collect();

    return Schema {
        seed: String::from(line1[1]),
        start: line2[2].parse().expect("!"),
        length: line3[2].parse().expect("!"),
    }
}

fn iter(input: String, step: usize) -> String {
    let mut result = input.clone();

    let piece = &input[step - 1 .. step*2 - 1];
    for c in piece.chars().rev() {
        result.push(c);
    }

    result
}


fn main() {
    let schema = read_input();

    let mut current = schema.seed;
    let mut i = 1;
    while current.len() < schema.start + schema.length {
        current = iter(current, i);
        i += 1;
    }

    let password = &current[schema.start - 1 .. schema.start + schema.length - 1];
    println!("{password}");
}
