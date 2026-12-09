use std::io;

// we hard-code the max size of the graph
// i also renamed node 2026 to 1681 in my input file
// this simplifies graph construction and i was lazy
const MAX_SIZE: u32 = 1681;

// read the input as a symmetric adjacency matrix
fn get_input() -> Vec<Vec<bool>> {
    let mut graph = Vec::new();

    for _ in 0..MAX_SIZE {
        let mut row = Vec::new();
        for _ in 0..MAX_SIZE {
            row.push(false);
        }
        graph.push(row);
    }

    loop {
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(size) => {
                if size == 0 {
                    break;
                } else {
                    // handle the input
                    let parts: Vec<&str> = line.split('-').collect();
                    let node = parts[0].parse::<usize>().expect("invalid input") - 1;

                    let connections = parts[1].split(",");
                    for conn in connections {
                        let other = conn.trim().parse::<usize>().expect("invalid input") - 1;

                        // put it in both ways
                        graph[node][other] = true;
                        graph[other][node] = true;
                    }
                }
            },
            Err(_) => {
                panic!("Can't read input!");
            }
        }
    }

    graph
}

// find the manhattan distance from one node to another
fn manhattan_distance(graph: &Vec<Vec<bool>>, a: usize, b: usize) -> u32 {
    // maintain list of distances to go
    let mut distances = Vec::new();
    for _ in 0..MAX_SIZE { 
        distances.push(u32::MAX);
    }
    distances[a] = 0;

    // maintain list of nodes to visit
    let mut queue = Vec::new();
    queue.push(a);

    // maintain list of visited nodes
    let mut visited = Vec::new();
    for _ in 0..MAX_SIZE { 
        visited.push(false);
    }

    while !queue.is_empty() {
        // grab one from the queue
        let node = queue.pop().expect("cannot be empty here");
        if visited[node as usize] {
            continue;
        }

        // for each neighbor of the node
        for i in 0..MAX_SIZE {
            if !graph[node as usize][i as usize] {
                continue;
            }

            // if we can get here via this node better, update it
            if distances[node as usize] + 1 < distances[i as usize] {
                distances[i as usize] = distances[node as usize] + 1;
                queue.push(i as usize);
                visited[i as usize] = false;
            }

            visited[node as usize] = true;
        }
    }

    distances[b]
}

// print info on edges in the graph
fn print_node_info(graph: &Vec<Vec<bool>>) {
    for i in 0..MAX_SIZE {
        let mut edges = 0;
        for j in 0..MAX_SIZE {
            if graph[i as usize][j as usize] {
                edges += 1;
            }
        }

        if edges == 2 {
            println!("node {i} is a corner!");
        }
    }
}

fn find_2026() {
    // point 0 is (47,30), distance = 37
    // point 1 is (29, 59), distance = 10
    // point 2 is (56, 35), distance = 41
    let point0 = (47, 30, 37);
    let point1 = (29, 59, 10);
    let point2 = (56, 35, 41);

    // try all the coords in this general range
    // ... this is not  the nicest code i have written
    for row in 0i32..70 {
        for col in 0i32..70 {
            // try it for all three points
            let mut found = true;
            for (r, c, dist) in [point0, point1, point2] {
                let rdiff = row - r;
                let cdiff = col - c;

                if rdiff.abs() + cdiff.abs() != dist {
                    found = false;
                }
            }
            if found {
                // print the node numbers (need to add 1 back for offsate)
                println!("Our 2026 point is at {row}, {col}!!!");
                return;
            }
        }
    }
}


// this program also doesn't TOTALLY solve the problem insofar as it doesn't print
// the whole thing on any input -- i simply found the distance for each point in the
// graph and tried to see what point lies those distances from the three given
fn main() {
    let graph = get_input();
    print_node_info(&graph);
    let dist0 = manhattan_distance(&graph, 1680, 0);
    println!("got one");
    let dist1 = manhattan_distance(&graph, 1680, 1);
    println!("got two");
    let dist2 = manhattan_distance(&graph, 1680, 2);

    println!("Distances: {dist0}, {dist1}, {dist2}");
    find_2026();
}
