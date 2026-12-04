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

fn count_squares(grid: Vec<Vec<char>>) -> u32 {
    let mut count = 0;

    // consider each tree A as an "upper-left" hand corner
    for arow in 0..grid.len() {
        for acol in 0..grid[0].len() {
            // skip non-trees
            if grid[arow][acol] != '#' {
                continue;
            }

            // scan right/down for each tree B to be  "upper-right" hand corner
            for brow in arow..grid.len() {
                for bcol in (acol + 1)..grid[0].len() {
                    if grid[brow][bcol] != '#' {
                        continue;
                    }
                    // must be different trees!
                    if arow == brow && acol == bcol {
                        continue;
                    }

                    // figure the row-diff and col-diff to go from A to B
                    let row_diff = brow - arow;
                    let col_diff = bcol - acol;

                    // compute where trees C and D must be (this makes no sense w/o a drawing)
                    let crow = brow + col_diff;
                    let ccol = bcol - row_diff;
                    let drow = crow - row_diff;
                    let dcol = ccol - col_diff;

                    // if they exits, incrment count
                    if crow < grid.len() && ccol < grid[0].len() && grid[crow][ccol] == '#' {
                        if drow < grid.len() && dcol < grid[0].len() && grid[drow][dcol] == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}


fn main() {
    let grid = read_forest();
    let squares = count_squares(grid);
    println!("{squares}");
}
