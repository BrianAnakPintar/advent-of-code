use std::{collections::HashMap, vec};

const INPUT: &str = include_str!("input.txt");

fn string_to_int_vec(s: &str) -> Vec<i64> {
    let mut res = vec![];
    for line in s.lines() {
        let num: i64 = line.parse().unwrap();
        res.push(num);
    }
    res
}

fn build_vec_pair(counter: HashMap<i64, i64>) -> Vec<(i64, i64)> {
    let mut res = vec![];
    for (key, count) in counter.iter() {
        res.push((*key, *count));
    }
    res.sort_by_key(|k| k.1);
    res
}

fn part1(input: &str) -> i64 {
    let num_vec = string_to_int_vec(input);

    let mut counter = HashMap::new();
    for num in num_vec {
        let count = counter.entry(num).or_insert(0);
        *count += 1;
    }
    let vec_pair = build_vec_pair(counter);

    let n = vec_pair.len();

    vec_pair[n - 1].0 * vec_pair[n - 2].0 * vec_pair[n - 3].0
}

fn part2(input: &str) -> i64 {
    let num_vec = string_to_int_vec(input);

    let mut counter = HashMap::new();
    for num in num_vec {
        let count = counter.entry(num).or_insert(0);
        *count += 1;
    }
    let vec_pair = build_vec_pair(counter);

    vec_pair[0].0 * vec_pair[1].0 * vec_pair[2].0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
