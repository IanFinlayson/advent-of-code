use std::io;

fn read_data() -> String {
    let mut prog = String::new();
    if let Ok(_) = io::stdin().read_line(&mut prog) {
        prog.trim().to_string()
    } else {
        panic!("Cannot read input")
    }
}

// return the next color
fn next_color(color: char) -> char {
    match color {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => panic!("Illegal color found")
    }
}

// return number of steps to get to a target color
fn count_trip(start: char, target: char) -> u32 {
    let mut steps = 1;
    let mut current = next_color(start);

    while current != target {
        steps += 1;
        current = next_color(current);
    }

    steps
}

// count the total number of steps for a program
fn count_steps(prog: &str) -> u32 {
    let mut steps = 0;
    let mut current = 'r';
    for next in prog.chars() {
        steps += count_trip(current, next);
        current = next;
    }

    steps
}

fn main() {
    let prog = read_data();
    let steps = count_steps(&prog);
    println!("{steps}");
}
