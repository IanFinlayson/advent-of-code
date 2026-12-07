use std::io;
use std::collections::HashSet;

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace
}

fn read_input() -> Vec<Button> {

    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => {
            // loop through line and add it to grid
            let mut buttons = Vec::new();
            let parts: Vec<&str> = line.trim().split_whitespace().collect();

            // go through each button
            for part in parts {
                // break it into chars as well
                let mut chars = Vec::new();
                for c in part.chars() {
                    chars.push(c);
                }

                // [A]
                if chars.len() == 3 {
                    // extract out the integer...
                    buttons.push(Button::Append(chars[1].to_digit(10).expect("invalid number")));
                }
                // [*A]
                else if chars[1] == '*' {
                    buttons.push(Button::Multiply(chars[2].to_digit(10).expect("invalid number")));
                }
                // [/A]
                else if chars[1] == '/' {
                    buttons.push(Button::Divide(chars[2].to_digit(10).expect("invalid number")));
                }
                // [A->B]
                else if chars[1] == '-' && chars[2] == '>' {
                    buttons.push(Button::Replace(chars[1].to_digit(10).expect("invalid number"),
                                                 chars[4].to_digit(10).expect("invalid number")));
                }
                // [oct]
                else  if part == "[oct]" {
                    buttons.push(Button::Octal);
                }
                // [bksp]
                else if part == "[bksp]" {
                    buttons.push(Button::Backspace);
                }
            }

            return buttons;
        },
        Err(_) => {
            panic!("Can't read input!");
        }
    }
}

fn dec_to_octal(mut time: u32) -> u32 {
    let mut octal = String::new();

    // 0 stays 0
    if time == 0 {
        return 0;
    }

    while time != 0 {
        octal.push_str((time / 8).to_string().as_str());
        time /= 8;
    }

    return octal.parse().expect("The number should always be valid");
}

fn process_button(time: u32, btn: &Button) -> u32 {
    match btn {
        Button::Append(digit) => {
            return time * 10 + digit;
        },

        Button::Multiply(amt) => {
            return time * amt;
        },

        Button::Divide(amt) => {
            return time / amt;
        },

        Button::Replace(before, after) => {
            // there's surely an easier way to do this lol
            let new = time.to_string().replace(before.to_string().as_str(), after.to_string().as_str());
            return new.parse().expect("The number should always be vaild");
        },

        Button::Octal => {
            return dec_to_octal(time);
        },

        Button::Backspace => {
            return time / 10;
        }
    }
}

// TODO
// make it go in three passes instead of just continually
// add to a new hashset for each generation, and then scan through all
// of them
fn main() {
    let buttons = read_input();

    // make a hash set of (time, num buttons pressed) and continuously add to it until done
    let mut reachable = HashSet::new();
    reachable.insert((0, 0));

    let mut modified = true;
    while modified {
        modified = false;
        let mut newuns = Vec::new();
        newuns.clear();

        for (time, pressed) in &reachable {
            // if we're out of time, move on
            if *pressed == 3 {
                continue;
            }

            // try pressing all the buttons we have
            for button in &buttons {
                let newtime = process_button(*time, button);

                if !reachable.contains(&(newtime, pressed + 1)) {
                    newuns.push((newtime, pressed + 1));
                    println!("adding ({newtime}, {pressed})");
                    modified = true;
                }
            }
        }

        // add the new ones
        for pair in &newuns {
            reachable.insert(*pair);
        }
    }

    let mut sum = 0;
    for (time, _) in &reachable {
        sum += time;
    }

    println!("{sum}");
}
