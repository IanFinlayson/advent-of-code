use std::io;
use std::iter::FromIterator;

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

fn prev_color(color: char) -> char {
    match color {
        'r' => 'v',
        'o' => 'r',
        'y' => 'o',
        'g' => 'y',
        'b' => 'g',
        'v' => 'b',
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

// return a maximal distance program from an initial one
fn maximize_prog(prog: String) -> String {
    let mut prog: Vec<char> = prog.chars().collect();
    let mut current = 'r';

    // go through each position in the string
    for i in 0..prog.len() {
        // keep going until we make a swap
        let mut changed = false;
        while !changed {
            // look forward for the current letter and swap it in here
            for j in i..prog.len() {
                // if the new one is current, swap it in
                if prog[j] == current {
                    let temp = prog[i];
                    prog[i] = prog[j];
                    prog[j] = temp;
                    changed = true;
                }
            }

            // if we didn't find this, move to the next one
            if !changed {
                current = prev_color(current);
            }
        }
    }

    String::from_iter(prog)
}

fn main() {
    let mut prog = read_data();
    prog = maximize_prog(prog);
    println!("{prog}");

    let steps = count_steps(&prog);
    println!("{steps}");
}
