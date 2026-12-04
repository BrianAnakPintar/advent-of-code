#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 1 ] || ! [[ "$1" =~ ^[0-9]+$ ]]; then
    echo "Usage: ./start_day.sh <day_number>"
    exit 1
fi

DAY=$(printf "day%02d" "$1")
DIR="$(dirname "$0")/src/bin/$DAY"

if [ -d "$DIR" ]; then
    echo "$DIR already exists."
    exit 1
fi

mkdir -p "$DIR"
touch "$DIR/input.txt"

cat << 'EOF' > "$DIR/main.rs"
const INPUT: &str = include_str!("input.txt");

fn part1(_input: &str) -> i64 {
    0
}

fn part2(_input: &str) -> i64 {
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
EOF

echo "Created $DIR"
echo "Run with: cargo run --bin $DAY"
