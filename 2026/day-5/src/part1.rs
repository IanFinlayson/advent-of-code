use std::io;
use std::collections::HashSet;

#[derive(Debug)]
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
                else if chars[2] == '-' && chars[3] == '>' {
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
        octal = (time % 8).to_string() + octal.as_str();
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

fn main() {
    let buttons = read_input();

    // we make a vector of hash sets of reachable numbers, one for each gen
    let mut reachable = Vec::new();
    let mut gen0 = HashSet::new();
    gen0.insert(0);
    reachable.push(gen0);

    // we then loop three times, for the three buttons we can push
    for i in 0..3 {
        // make a new HashSet for this generation
        let mut nextgen = HashSet::new();

        // for each thing in the old gen, try all the buttons, adding to new
        for time in &reachable[i] {
            for button in &buttons {
                let newtime = process_button(*time, button);
                nextgen.insert(newtime);
                //println!("turned {time} into {newtime} with {:?}", button);
            }
        }

        reachable.push(nextgen);
    }

    // collapse all the times in any gen into one set
    let mut collapsed = HashSet::new();
    for g in reachable {
        for time in g {
            collapsed.insert(time);
        }
    }

    /* count em up */
    let mut sum = 0;
    for time in collapsed {
        println!("We got {time}");
        sum += time;
    }

    println!("{sum}");
}
