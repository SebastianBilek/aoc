use std::{cmp::max, collections::{HashMap, HashSet, VecDeque}, thread::sleep, time::Duration};

const INPUT: &str = include_str!("./6.in");

const _TEST: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

fn register_row(x: &str, graph: &mut HashMap<usize, Vec<usize>>) {
    if x.is_empty() {
        return;
    }

    let from_to: Vec<&str> = x.split('-').collect();

    let from = from_to[0].to_string().parse::<usize>().unwrap();

    let _ = from_to[1].split(',').map(
        |x| {
            let to = x.to_string().parse::<usize>().unwrap();

            match graph.get_mut(&from) {
                Some(x) => x.push(to),
                None => {let _ = graph.insert(from, vec![to]);},
            };

            match graph.get_mut(&to) {
                Some(x) => x.push(from),
                None => {let _ = graph.insert(to, vec![from]);},
            };
        }
    ).last();
}

fn bfs<F>(graph: &HashMap<usize, Vec<usize>>, start: usize, mut visit: F)
where F: FnMut((usize, usize)) -> bool
{
    let mut visited: HashSet<usize> = HashSet::new();
    let mut to_visit = VecDeque::<(usize, usize)>::new();
    let mut visiting = (start, 0);

    to_visit.push_back(visiting);
    visited.insert(visiting.0);

    // while !corners.contains(&visiting.0) && visiting.0 != first_corner {
    while !to_visit.is_empty() || visiting.1 == 0 {
        visiting = to_visit.pop_front().unwrap();
        graph.get(&visiting.0).unwrap().iter().map(
            |x| {
                if visited.contains(x) {
                    return;
                }
                to_visit.push_back((*x, visiting.1 + 1));
                visited.insert(*x);
            }
        ).last();

        if visit(visiting) {
            return;
        }
    }
}

pub fn run() {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();

    let _ = INPUT.split('\n').map(
        |x| register_row(x, &mut graph)
    ).last();

    let corners: HashSet<usize> = graph.iter().filter(|x| x.1.len() == 2).map(|x| *x.0).collect();

    let mut side_length = 0;
    let mut first_corner = *corners.iter().next().unwrap();

    bfs(&graph, first_corner,
        |visiting| {
            if corners.contains(&visiting.0) && visiting.1 != 0 {
                side_length = visiting.1 + 1;
                return true;
            }
            false
        }
    );

    let mut side_length_nodes: HashSet<usize> = HashSet::new();

    bfs(&graph, first_corner,
        |visiting| {
            if visiting.1 == side_length {
                return true;
            }
            if visiting.1 == side_length - 1 {
                side_length_nodes.insert(visiting.0);
            }
            false
        }
    );

    let mut candidates = HashSet::new();

    bfs(&graph, *corners.iter().nth(1).unwrap(),
        |visiting| {
            if visiting.1 == side_length {
                return true;
            }
            if visiting.1 == side_length - 1 && side_length_nodes.contains(&visiting.0) {
                candidates.insert(visiting.0);
            }
            false
        }
    );

    let mut center = 0;

    bfs(&graph, *corners.iter().nth(2).unwrap(),
        |visiting| {
            if visiting.1 == side_length {
                return true;
            }
            if visiting.1 == side_length - 1 && side_length_nodes.contains(&visiting.0) {
                center = visiting.0;
                return true;
            }
            false
        }
    );

    println!("center: {:?}", center);

    let mut coordinates = HashMap::<usize, (usize, usize)>::new();

    first_corner = *corners.iter().nth(2).unwrap();

    let x_axis = graph.get(&first_corner).unwrap()[0];

    coordinates.insert(first_corner, (0, 0));
    coordinates.insert(x_axis, (1, 0));
    coordinates.insert(graph.get(&first_corner).unwrap()[1], (0, 1));

    // let first_target = graph.get(&x_axis).unwrap().iter().find(|x| graph.get(x).unwrap().len() == 3).unwrap();

    bfs(&graph, first_corner,
        |visiting| {
            if coordinates.contains_key(&visiting.0) {
                return false;
            }
            let target_adj = graph.get(&visiting.0).unwrap();
            let fixed: Vec<&(usize, usize)> = target_adj.iter().filter(|x| coordinates.contains_key(x))
                .map(|x| coordinates.get(x).unwrap())
                .collect();

            // sleep(Duration::from_millis(100));

            if fixed.len() == 1 {
                if fixed[0].0 == 0 {
                    // println!("fixedlen: {:?}, inserting {:?}", fixed, (0, fixed[0].1+1));
                    coordinates.insert(visiting.0, (0, fixed[0].1 + 1));
                    return false;
                }
                // println!("fixedlen: {:?}, inserting {:?}", fixed, (fixed[0].0+1, 0));
                coordinates.insert(visiting.0, (fixed[0].0+1, 0));
                return false;
            }

            // println!("fixedlen: {:?}, coordinate: {:?}", fixed, (max(fixed[0].0, fixed[1].0), max(fixed[0].1, fixed[1].1)));

            coordinates.insert(
                visiting.0,
                (max(fixed[0].0, fixed[1].0), max(fixed[0].1, fixed[1].1))
            );
            false
        }
    );

    println!("1: {:?}, 2: {:?}, 3: {:?}, 2026: {:?}, e: {:?}",
        coordinates.get(&1).unwrap(),
        coordinates.get(&2).unwrap(),
        coordinates.get(&3).unwrap(),
        coordinates.get(&2026).unwrap(),
        (
        coordinates.get(corners.iter().nth(1).unwrap()).unwrap(),
        coordinates.get(corners.iter().next().unwrap()).unwrap(),
        coordinates.get(corners.iter().nth(3).unwrap()).unwrap(),
        coordinates.get(&center).unwrap())
    );
}

#[cfg(test)]
mod tests {
    // This test writes to a file
    #[test]
    fn test_adjust() {
    }
}

