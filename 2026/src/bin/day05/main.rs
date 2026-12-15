use std::collections::HashSet;

const INPUT: &str = include_str!("input.txt");

enum Operation {
    Append(i64),   // [A]
    Multiply(i64), // [*A]
    Divide(i64),   // [/A]
    Set(i64, i64), // [A->B]
    Octal(),       // [oct]
    Backspace(),   // [bksp]
}

// returns the value of num where from is replaced with to
fn replace(num: i64, from: i64, to: i64) -> i64 {
    num.to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap_or(num)
}

fn backtrack(state: i64, ops: &Vec<Operation>, set: &mut HashSet<i64>, layer: i64) {
    if layer > 3 {
        return;
    }

    set.insert(state);
    for op in ops {
        match op {
            Operation::Append(x) => {
                if state == 0 {
                    backtrack(*x, ops, set, layer + 1);
                } else {
                    // Note: I'm assuming x < 10
                    backtrack(state * 10 + x, ops, set, layer + 1);
                }
            }
            Operation::Multiply(x) => {
                backtrack(state * x, ops, set, layer + 1);
            }
            Operation::Divide(x) => {
                backtrack(state / x, ops, set, layer + 1);
            }
            Operation::Set(x, y) => {
                backtrack(replace(state, *x, *y), ops, set, layer + 1);
            }
            Operation::Octal() => {
                let octal_str = format!("{:o}", state);
                let octal_num: i64 = octal_str.parse().expect("should be parseable");
                backtrack(octal_num, ops, set, layer + 1);
            }
            Operation::Backspace() => {
                backtrack(state / 10, ops, set, layer + 1);
            }
        }
    }
}

fn backtrack_2(state: i64, ops: &Vec<Operation>, set: &mut HashSet<i64>) {
    if state > 9999 || set.contains(&state) {
        return;
    }

    set.insert(state);
    for op in ops {
        match op {
            Operation::Append(x) => {
                if state == 0 {
                    backtrack_2(*x, ops, set);
                } else {
                    // Note: I'm assuming x < 10
                    backtrack_2(state * 10 + x, ops, set);
                }
            }
            Operation::Multiply(x) => {
                backtrack_2(state * x, ops, set);
            }
            Operation::Divide(x) => {
                backtrack_2(state / x, ops, set);
            }
            Operation::Set(x, y) => {
                backtrack_2(replace(state, *x, *y), ops, set);
            }
            Operation::Octal() => {
                let octal_str = format!("{:o}", state);
                let octal_num: i64 = octal_str.parse().expect("should be parseable");
                backtrack_2(octal_num, ops, set);
            }
            Operation::Backspace() => {
                backtrack_2(state / 10, ops, set);
            }
        }
    }
}

fn get_all_combinations(ops: Vec<Operation>) -> i64 {
    let start = 0;
    let mut seen: HashSet<i64> = HashSet::new();
    backtrack(start, &ops, &mut seen, 0);
    
    let mut ans = 0;
    for item in seen.iter() {
        ans += item;
    }
    ans
}

fn get_all_combinations_2(ops: Vec<Operation>) -> i64 {
    let start = 0;
    let mut seen: HashSet<i64> = HashSet::new();
    backtrack_2(start, &ops, &mut seen);
    
    let mut ans = 0;
    for item in seen.iter() {
        ans += item;
    }
    ans
}

fn parse_operation(token: &str) -> Operation {
    let inner = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("invalid operation token: {token}"));

    if inner == "oct" {
        Operation::Octal()
    } else if inner == "bksp" {
        Operation::Backspace()
    } else if let Some(val) = inner.strip_prefix('*') {
        Operation::Multiply(val.parse().expect("invalid multiply operand"))
    } else if let Some(val) = inner.strip_prefix('/') {
        Operation::Divide(val.parse().expect("invalid divide operand"))
    } else if let Some((from, to)) = inner.split_once("->") {
        Operation::Set(
            from.parse().expect("invalid set 'from' operand"),
            to.parse().expect("invalid set 'to' operand"),
        )
    } else {
        Operation::Append(inner.parse().expect("invalid append operand"))
    }
}

fn parse_operations(input: &str) -> Vec<Operation> {
    input.split_whitespace().map(parse_operation).collect()
}

fn part1(input: &str) -> i64 {
    let ops = parse_operations(input);

    get_all_combinations(ops)
}

fn part2(input: &str) -> i64 {
    let ops = parse_operations(input);

    get_all_combinations_2(ops)
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
