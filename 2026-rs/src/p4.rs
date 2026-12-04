
// use std::io::fs;

const INPUT: &str = include_str!("./4.in");

pub fn adjust_pattern(input: &String, cursor: usize, pattern: &mut String) -> bool {
    for index in 0..pattern.len() {
        let target = index + cursor;

        if target >= input.len() {
            return true;
        }

        let target_char = input.as_bytes()[target] as char;
        if target_char == '?' {
            continue;
        }

        let pattern_char = pattern.as_bytes()[index] as char;

        if pattern_char == target_char {
            continue;
        }

        if pattern_char == '?' {
            pattern.replace_range(index..(index+1), target_char.to_string().as_str());

            continue;
        }

        return false;
    }

    true
}

pub fn try_size(input: &String, size: usize) -> bool {
    let mut pattern = "?".repeat(size);
    let mut cursor = 0;

    while cursor < input.len() {
        if !adjust_pattern(input, cursor, &mut pattern) {
            return false;
        }
        cursor += size;
    }

    true
}

pub fn min_pattern(input: &String) -> usize {
    for size in 1..input.len() {
        if try_size(input, size) {
            return size
        }
    }

    input.len()
}

pub fn run() {
    let input: Vec<String> = INPUT.split('\n')
        .map(String::from).collect();

    let solution: usize = input.iter().map(min_pattern).sum();

    println!("p4a: {:?}", solution);
    let mut everything: String = String::from(INPUT);
    let solution: Vec<u8> = unsafe {
        everything.as_bytes().iter().filter(|x| **x as char != '\n').copied().collect()
    };

    let solution: String = String::from_utf8(solution).unwrap();

    println!("{}", solution.len());

    println!("p4b: {:?}", min_pattern(&solution));
}

#[cfg(test)]
mod tests {
    // This test writes to a file
    #[test]
    fn test_adjust() {
        let input = String::from("hello");
        let mut pattern = String::from("ha");

        assert!(!super::adjust_pattern(&input, 0, &mut pattern));
    }

    #[test]
    fn test_try() {
        let input = String::from("hello");
        let mut pattern = String::from("ha");

        assert!(!super::try_size(&input, 1));
    }

    #[test]
    fn test_2() {
        let input = String::from("o??v???y");

        assert_eq!(super::min_pattern(&input), 5);
    }
}

