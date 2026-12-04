use std::collections::HashMap;

const INPUT: &str = include_str!("input.txt");

fn string_to_int_vec(s: &str) -> Vec<i64> {
    s.lines()
        .map(|num_str| num_str.parse().expect("Failed to turn str -> i64"))
        .collect()
}

fn sorted_by_frequency(counter: HashMap<i64, i64>) -> Vec<(i64, i64)> {
    let mut res: Vec<(i64, i64)> = counter.into_iter().collect();
    res.sort_by_key(|k| k.1);
    res
}

fn obtain_sorted_frequency_vec(input: &str) -> Vec<(i64, i64)> {
    let num_vec = string_to_int_vec(input);

    let mut counter = HashMap::new();
    for num in num_vec {
        let count = counter.entry(num).or_insert(0);
        *count += 1;
    }
    sorted_by_frequency(counter)
}

fn part1(input: &str) -> i64 {
    let freq_vec = obtain_sorted_frequency_vec(input);
    let n = freq_vec.len();
    freq_vec[n - 1].0 * freq_vec[n - 2].0 * freq_vec[n - 3].0
}

fn part2(input: &str) -> i64 {
    let freq_vec = obtain_sorted_frequency_vec(input);
    freq_vec[0].0 * freq_vec[1].0 * freq_vec[2].0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
