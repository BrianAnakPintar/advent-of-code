const INPUT: &str = include_str!("input.txt");

// this checks if we can use a substring size p to create string s.
fn verify_length_p(s: &str, p: usize) -> bool {
    let n = s.len();
    if p >= n {
        return true;
    }

    let mut letter_map = vec![' '; p];
    for (i, ch) in s.chars().enumerate() {
        if ch == '?' {
            continue;
        }

        let my_idx = i % p;

        if letter_map[my_idx] == ' ' || letter_map[my_idx] == ch {
            letter_map[my_idx] = ch;
            continue;
        }

        return false;
    }
    true
}

fn get_length_p(s: &str) -> usize {
    let n = s.len();

    for i in 1..n {
        if verify_length_p(s, i) {
            return i;
        }
    }
    return n;
}

fn part1(input: &str) -> i64 {
    let mut ans = 0;
    for line in input.lines() {
        ans += get_length_p(line);
    }
    i64::try_from(ans).expect("overflow")
}

fn part2(input: &str) -> i64 {
    let mut long_line = String::new();
    for line in input.lines() {
        long_line.push_str(line);
    }
    i64::try_from(get_length_p(&long_line)).expect("overflow")
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
