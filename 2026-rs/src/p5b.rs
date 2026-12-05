use std::{collections::HashSet, fmt::Octal};


const INPUT: &str = "[*8] [8] [oct] [/2] [*9] [1->9] [0->9] [bksp] [2]";

const NUM: usize = 9;

fn sub_from_to(i: char, x: char, y: char) -> char {
    if i == x {
        return y;
    }
    return i;
}


fn apply(input: usize, operation: usize) -> usize {
    match operation {
        0 => input * 8,
        1 => (input * 10) + 8,
        2 => format!("{input:o}").parse::<usize>().unwrap(), // using the octal formatter lol.
        3 => input / 2,
        4 => input * 9,
        // holy slop (human slop)
        5 => String::from_utf8(format!("{input}").chars().map(|x| sub_from_to(x, '1', '9') as u8).collect()).unwrap().parse::<usize>().unwrap(),
        6 => String::from_utf8(format!("{input}").chars().map(|x| sub_from_to(x, '0', '9') as u8).collect()).unwrap().parse::<usize>().unwrap(),
        7 => input / 10,
        8 => (input * 10) + 2,
        _ => 0
    }
}

fn compute(i: usize, j: usize, k: usize) -> usize {
    let mut running = 0;

    for op in [i, j, k] {
        running = apply(running, op);
    }

    running
}

pub fn run() {
    let mut unique = HashSet::<usize>::new();

    for i in 0..NUM {
        for j in 0..NUM {
            for k in 0..NUM {
                let result = compute(i, j, k);
                unique.insert(result);
            }
        }
    }

    let solution: usize = unique.iter().sum();

    println!("p5: {solution}");
}

