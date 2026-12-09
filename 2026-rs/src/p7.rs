use std::{collections::{HashMap, HashSet, VecDeque}, thread::sleep, time::Duration};

const INPUT: &str = include_str!("./7.in");

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Connection {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
    // center, side
    Opposite(String, String)
}

fn push_vec(graph: &mut HashMap<String, Vec<Connection>>, key: String, item: Connection) {
    match graph.get(&key) {
        Some(_x) => {},
        None => {graph.insert(key.clone(), vec![]);},
    }

    graph.get_mut(&key).unwrap().push(item);
}

fn parse_row(graph: &mut HashMap<String, Vec<Connection>>, row: &str) {
    let row: Vec<&str> = row.split_whitespace().collect();

    match row[2] {
        "at" => {
            let xy: Vec<isize> = row[3].split(',').map(|x| x.to_string().parse::<isize>().unwrap()).collect();

            push_vec(graph, row[0].to_string(), Connection::At(
                xy[0],
                xy[1]
            ));
        },
        "between" => {
            push_vec(graph, row[0].to_string(), Connection::Between(
                row[3].to_string(),
                row[5].to_string()
            ));

            push_vec(graph, row[3].to_string(), Connection::Opposite(
                row[0].to_string(),
                row[5].to_string()
            ));
            push_vec(graph, row[5].to_string(), Connection::Opposite(
                row[0].to_string(),
                row[3].to_string()
            ));
        }
        // from
        _ => {
            // if row[4] == "MWK" {
            //     return;
            // }
            let xy: Vec<isize> = row[2].split(',').map(|x|{
                let mut n: isize = 1;
                if x.starts_with('-') {
                    n = -1;
                }
                let x = x[1..x.len()].to_string().parse::<isize>().unwrap();
                n * x
            }
            ).collect();

            push_vec(graph, row[0].to_string(), Connection::From(xy[0], xy[1], row[4].to_string()));
            push_vec(graph, row[4].to_string(), Connection::From(-xy[0], -xy[1], row[0].to_string()));
        }
    }
}



pub fn run() {
    let mut graph: HashMap<String, Vec<Connection>> = HashMap::new();

    INPUT.split('\n').map(|x| {
        if x.is_empty() {
            return;
        }
        parse_row(&mut graph, x);}).last();

    // bfs(&mut graph, "SHOVEL".to_string(), |_x| {true});
    //
    // println!("shovel: {:?}", graph.get("SHOVEL"));
    println!("size: {}", graph.len());

    // return;
    bfs(&mut graph, "X".to_string(), |_x| {true});
    // println!("x: {:?}", ["RSK", "GTT", "VRG", "JFVQF", "FBVQ", "MWM"].iter().map(|x|(x, graph.get(*x).unwrap())).collect::<std::vec::Vec<(&&str, &std::vec::Vec<Connection>)>>());
    println!("x: {:?}", ["FSV", "FD", "GHB", "CVB", "VSRT"].iter().map(|x|(x, graph.get(*x).unwrap())).collect::<std::vec::Vec<(&&str, &std::vec::Vec<Connection>)>>());
    // part b complicates things alot more..
}

#[cfg(test)]
mod tests {
    // This test writes to a file
    #[test]
    fn test_() {
    }
}

fn bfs<F>(graph: &mut HashMap<String, Vec<Connection>>, start: String, mut visit: F)
where F: FnMut((isize, isize)) -> bool
{
    let mut visited: HashSet<String> = HashSet::new();
    let mut to_visit = VecDeque::<String>::new();
    let mut topo_evaluate = VecDeque::<String>::new();

    to_visit.push_back(start.clone());
    topo_evaluate.push_back(start.clone());
    // visited.insert(start.clone());
    let mut visiting;
    let mut visit_satisfied: bool;
    let mut unsatisfied = 0;

    while !to_visit.is_empty() {
        visit_satisfied = false;
        visiting = to_visit.pop_front().unwrap();
        topo_evaluate.push_back(visiting.clone());
        visited.insert(visiting.clone());

        graph.get(&visiting).unwrap_or_else(|| panic!("failed on {}, topo {:?}", visiting, topo_evaluate)).clone().iter().map(|x| match x {
            Connection::At(_, _) => {
            },
            Connection::From(_, _, node) => {
                if visited.contains(node) {
                    return;
                }
                to_visit.push_back(node.clone());
                visit_satisfied = true;
                // topo_evaluate.push_back(node.clone());
            }
            Connection::Between(x, y) => {
                if visited.contains(x) || visited.contains(y) {
                    return;
                }
                to_visit.push_back(x.clone());
                to_visit.push_back(y.clone());
                visit_satisfied = true;
                // topo_evaluate.push_back(x.clone());
                // topo_evaluate.push_back(y.clone());
            },
            Connection::Opposite(x, y) => {
                if visited.contains(x) || visited.contains(y) {
                    return;
                }
                to_visit.push_back(x.clone());
                to_visit.push_back(y.clone());
                visit_satisfied = true;
                // topo_evaluate.push_back(x.clone());
                // topo_evaluate.push_back(y.clone());
            }
        }).last();

        if !visit_satisfied {
            unsatisfied += 1;
        }
    }

    println!("unsatisfied visits: {:?}", unsatisfied);

    while !topo_evaluate.is_empty() {
        visiting = topo_evaluate.pop_back().unwrap();
        // sleep(Duration::from_millis(100));
        // println!("visiting: {}", visiting);

        graph.get(&visiting).unwrap().clone().iter().map(|x| match x {
            Connection::At(x, y) => {
                    graph.insert(visiting.clone(), vec![Connection::At(*x, *y)]);
            },
            Connection::From(dx, dy, node) => {
                if let Connection::At(x, y) = graph.get(node).unwrap_or_else(|| panic!("node btw: {}", node.as_str()))[0] {
                    graph.insert(visiting.clone(), vec![Connection::At(x + dx, y + dy)]);
                    // println!("ats from");
                } else {
                    // println!("from but no ats");
                    // panic!("topo failed")
                }
            },
            Connection::Between(x, y) => {
                if let Connection::At(x1, y1) = graph.get(x).unwrap()[0] {
                    if let Connection::At(x2, y2) = graph.get(y).unwrap()[0] {
                        graph.insert(visiting.clone(), vec![Connection::At((x1 + x2)/2, (y1 + y2)/2)]);
                        // println!("ats between");
                    } else {
                        // panic!("topo failed")
                    }
                } else {
                    // panic!("topo failed")
                }
            },
            Connection::Opposite(x, y) => {
                if let Connection::At(x1, y1) = graph.get(x).unwrap()[0] {
                    if let Connection::At(x2, y2) = graph.get(y).unwrap()[0] {
                        graph.insert(visiting.clone(), vec![Connection::At(x1 * 2 - x2, y1 * 2 - y2)]);
                    } else {
                        // panic!("topo failed")
                    }
                } else {
                    // panic!("topo failed")
                }
            }
        }).last();
    }
}


// fn bfs2(graph: &mut HashMap<String, Vec<Connection>>, start: String)
// {
//     let mut ats_exist: HashMap::<String, (isize, isize)> = graph.iter().filter(
//         |(x, y)| y.iter().any(|x| if let Connection::At(_, _) = x {true} else {false})
//     ).map(|(x, y)|
//         (x.clone(), 
//             if let Connection::At(x, y) = y.iter().find(|x| if let Connection::At(_, _) = x {true} else {false}).unwrap().clone() {
//                 (x, y)
//             } else {
//                 panic!("oof")
//             }
//         )
//     ).collect();
//
//     let mut ats_todo: VecDeque::<(&String, &(isize, isize))> = ats_exist.iter().collect();
//
//     while !ats_todo.is_empty() {
//         let at = ats_todo.pop_front().unwrap();
//
//         graph.get(at.0).unwrap().clone().iter().map(
//             |x| {
//                 match x {
//                     Connection::At(_, _) => {},
//                     Connection::From(x, y, node) => {
//                         if ats_exist.get(node).is_some() {
//                             return;
//                         }
//                         push_vec(graph, node.clone(), Connection::At(at.1.0 - x, at.1.1 - y));
//                     },
//                     Connection::Between(String, String) => {
//                         if ats_exist.get(node).is_some() {
//                             return;
//                         }
//                         push_vec(graph, node.clone(), Connection::At(at.1.0 - x, at.1.1 - y));
//                     },
//                     // center, side
//                     Connection::Opposite(String, String) => {},
//                 }
//             }
//         );
//     }
// }
