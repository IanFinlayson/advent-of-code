use std::io;

fn read_input() -> Vec<String> {
    let mut barcodes: Vec<String> = Vec::new();
    loop {
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(size) => {
                if size == 0 {
                    break;
                } else {
                    barcodes.push(line.trim().to_string());
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    barcodes
}

// tells us if a printer program can make a given barcode
fn can_produce(prog_string: &str, barcode: &str) -> bool {
    // we make a copy of the prog, so we can mutate it easily
    let mut prog: Vec<char> = Vec::new();
    for c in prog_string.chars() {
        prog.push(c);
    }
    let mut pi = 0;

    // for each char in the barcode
    for c in barcode.chars() {
        // go through possible cases
        if prog[pi] == c {
            // it matches, we good
        } else if c == '?' {
            // it doesn't matter what we do, good
        } else if prog[pi] == '?' {
            // the question mark's gotta lock in
            prog[pi] = c;
        } else {
            // no bueno
            return false;
        }

        // move to next one
        pi = (pi + 1) % prog.len();
    }

    true
}

fn min_prog(barcode: String) -> String {
    for i in 0..barcode.len() {
        let prog = barcode.get(0..i + 1).expect("Thing out of range??");
        if can_produce(prog, barcode.as_str()) {
            return String::from(prog);
        }
    }

    // I should return None but eh
    return String::from("this should never happen");
}

fn main() {
    let barcodes = read_input();
    let mut total = 0;
    
    for b in barcodes {
        let min = min_prog(b);
        total += min.len();
    }

    println!("{total}");
}



