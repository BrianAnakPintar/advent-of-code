use std::{collections::HashMap, hash::Hash, sync::LazyLock};

const INPUT: &str = include_str!("input.txt");

static PATTERN: LazyLock<HashMap<char, i64>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

fn part1(input: &str) -> i64 {
    let mut curr_state = 'r';
    let mut total_dist = 0;
    for ch in input.chars() {
        let pattern_size: i64 = PATTERN.len().try_into().expect("usize too big");

        let curr_loc = PATTERN[&curr_state];
        let next_loc = PATTERN[&ch];

        let dist = if next_loc < curr_loc {
            pattern_size + next_loc - curr_loc
        } else if next_loc == curr_loc {
            pattern_size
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
    let mut counter: HashMap<char, i64> = HashMap::new();
    for ch in input.chars() {
        let count = counter.entry(ch).or_insert(0);
        *count += 1;
    }

    let pattern = "rvbgyo";
    let mut final_str = String::new();
    for ch in pattern.chars() {
        let count = counter.entry(ch).or_default();
        let s = String::from(ch).repeat((*count).try_into().unwrap_or(0));
        final_str.push_str(&s);
    }

    println!("{final_str}");
    part1(&final_str)
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
