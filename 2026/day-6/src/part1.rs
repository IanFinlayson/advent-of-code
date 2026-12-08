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

// remove nodes which have exactly 2 connections
fn remv_2cons(graph: &mut Vec<Vec<bool>>) {
    // we don't remove it while scanning, so make a list to remove
    let mut to_remv = Vec::new();

    for i in 0..MAX_SIZE {
        let mut edges = 0;
        for j in 0..MAX_SIZE {
            if graph[i as usize][j as usize] {
                edges += 1;
            }
        }

        if edges == 2 {
            to_remv.push(i);
            println!("    Node {i} has 2 edges, removing it");
        }
    }

    // now remove them
    for node in to_remv {
        for i in 0..MAX_SIZE {
            graph[node as usize][i as usize] = false;
            graph[i as usize][node as usize] = false;
        }
    }
}

// return the total number of edges in the graph
fn count_edges(graph: &Vec<Vec<bool>>) -> u32 {
    let mut edges = 0;
    for i in 0..MAX_SIZE {
        for j in 0..MAX_SIZE {
            if graph[i as usize][j as usize] {
                edges += 1;
            }
        }
    }

    edges
}

// get rid of nodes/edges from outside until we have a smaller graph
fn trim(mut graph: &mut Vec<Vec<bool>>) {
    loop {
        remv_2cons(&mut graph);

        let edges = count_edges(&graph);
        println!("Got down to {edges} edges");
        if edges < 20 {
            break;
        }
    }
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

        if edges > 0 {
            println!("node {i} has {edges} edges");
        }
    }
}

// this program doesn't TOTALLY solve the problem insofar as it doesn't print
// the one node at the center -- i just trim the graph and print the remaining
// connections which enabled me to see which one was at the center of the graph
fn main() {
    let mut graph = get_input();
    trim(&mut graph);
    print_node_info(&graph);
}
