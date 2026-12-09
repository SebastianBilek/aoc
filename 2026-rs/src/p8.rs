// use std::io::fs;

use std::{ thread::sleep, time::Duration};

const SEED: &str = "scqtfwkp";
const PASSWORD_START: usize = 1324;
const PASSWORD_LENGTH: usize = 16;
const ADD: usize = 100_000_000_000_000;

const TEST: &str = "abcde";

pub fn run() {
    part1();
    part2(
        SEED,
        PASSWORD_START,
        PASSWORD_LENGTH,
        ADD
    );
    // part2(
    //     "abcde",
    //    60,
    //     8,
    //     ADD
    // );
}

fn part2(seed: &str, password_start: usize, password_length: usize, add: usize) {
    let mut build: Vec<u8> = Vec::from(seed.as_bytes());
    let mut step: usize = 1;

    let mut target = password_length + password_start + add;

    // quadratic formula. working out is on paper...
    let mut step_required = (
        (((1 + 8 * (target - seed.len())) as f64).sqrt() - 1.0)
        / 2.0
    ).ceil() as usize;

    let mut size_required = step_required * 2;

    while build.len() < size_required {
        let mut other = Vec::from(
            &build[(step - 1)..(step*2-1)]
        ).iter().rev().map(|x|*x).clone().collect::<Vec<u8>>();

        build.append(
            &mut other
        );
        // sleep(Duration::from_millis(100));
        // println!("build: {}", String::from_utf8(build.clone()).unwrap());

        step+=1;
    }

    // yeah...
    target = target - password_length;

    // size of previous step
    let reference_index = seed.len() + (step_required - 1) * (step_required + 0) / 2;

    let result_step = Vec::from(
        &build[(step_required - 1)..(step_required*2-1)]
    ).iter().rev().map(|x|*x).clone().collect::<Vec<u8>>();

    // println!("search: {:?}, index: {}, real?: {:?}, step range: {:?}",
    //     (String::from_utf8(result_step.clone()).unwrap().find("edebcaac"), target),
    // target - reference_index - 1,
    //     String::from_utf8(result_step[(20)..(30)].to_vec()).unwrap(),
    //     (reference_index, seed.len() + (step_required - 0) * (step_required + 1) / 2)
    // );

    println!("result: {:?}",
        String::from_utf8(result_step[(target - reference_index - 1)..(target - reference_index + password_length - 1)].to_vec()).unwrap()
    );
}

fn part1() {
    let mut build: Vec<u8> = Vec::from(SEED.as_bytes());
    let mut step: usize = 1;

    while (build.len() < PASSWORD_LENGTH + PASSWORD_START) {
        let mut other = Vec::from(
            &build[(step - 1)..(step*2-1)]
        ).iter().rev().map(|x|*x).clone().collect::<Vec<u8>>();

        build.append(
            &mut other
        );
        // sleep(Duration::from_millis(100));
        // println!("build: {}", String::from_utf8(build.clone()).unwrap());

        step+=1;
    }

    println!("result: {}",
        String::from_utf8(build[(PASSWORD_START-1)..(PASSWORD_START+PASSWORD_LENGTH - 1)].to_vec()).unwrap()
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_adjust() {
    }
}

