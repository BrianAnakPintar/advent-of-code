use std::{collections::HashMap, iter::repeat_n};

const INPUT: &str = include_str!("input.txt");

fn color_index(ch: char) -> i64 {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected color: {ch}"),
    }
}

fn part1(input: &str) -> i64 {
    let mut curr_state = 'r';
    let mut total_dist = 0;
    for ch in input.chars() {
        let pattern_size: i64 = 6;

        let curr_loc = color_index(curr_state);
        let next_loc = color_index(ch);

        let dist = if next_loc <= curr_loc {
            pattern_size + next_loc - curr_loc
        } else {
            next_loc - curr_loc
        };
        total_dist += dist;
        curr_state = ch
    }

    total_dist
}

fn part2(input: &str) -> i64 {
    // Greedily order the input.
    let mut counter: HashMap<char, usize> = HashMap::new();
    for ch in input.chars() {
        *counter.entry(ch).or_default() += 1;
    }

    let mut final_str = String::with_capacity(input.len());
    for ch in "rvbgyo".chars() {
        let count = counter.get(&ch).copied().unwrap_or(0);
        final_str.extend(repeat_n(ch, count));
    }

    part1(&final_str)
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
