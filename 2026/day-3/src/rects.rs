use std::io;

fn read_forest() -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    loop {
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(size) => {
                if size == 0 {
                    break;
                } else {
                    // loop through line and add it to grid
                    let mut row: Vec<char> = Vec::new();
                    for c in line.trim().chars() {
                        row.push(c);
                    }
                    grid.push(row);
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    grid
}

// TODO shit, we need to bail after the first # we find in the way!
fn count_squares(grid: Vec<Vec<char>>) -> u32 {
    let mut count = 0;

    // consider each # as an upper-left hand corner
    for urow in 0..grid.len() {
        for lcol in 0..grid[0].len() {
            // skip non-trees
            if grid[urow][lcol] != '#' {
                continue;
            }

            // scan right for #, for each one
            for rcol in (lcol + 1)..grid[0].len() {
                if grid[urow][rcol] != '#' {
                    continue;
                }

                // scan down for #, for each one
                for brow in (urow + 1)..grid.len() {
                    if grid[urow][rcol] != '#' {
                        continue;
                    }

                    // if there is the corresponding bottom-left corner, count++
                    if grid[brow][lcol] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let grid = read_forest();
    for row in &grid {
        for c in row {
            print!("{c}");
        }
        println!();
    }

    let squares = count_squares(grid);
    println!("{squares}");
}
