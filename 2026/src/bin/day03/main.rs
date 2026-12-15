const INPUT: &str = include_str!("input.txt");

fn string_line_to_bool_vec(s: &str) -> Vec<bool> {
    s.chars()
        .map(|s| {
            if s == '#' {
                return true;
            }
            return false;
        })
        .collect()
}

fn create_tree_grid(s: &str) -> Vec<Vec<bool>> {
    s.lines().map(string_line_to_bool_vec).collect()
}

fn count_squares(grid: &Vec<Vec<bool>>, pos: (usize, usize)) -> i64 {
    let (m, n) = (grid.len(), grid[0].len());
    let (i, j) = pos;

    let mut ans = 0;
    let mut square_size = 1;
    while i + square_size < m && j + square_size < n {
        let is_square = grid[i][j]
            && grid[i + square_size][j]
            && grid[i][j + square_size]
            && grid[i + square_size][j + square_size];
        if is_square {
            ans += 1;
        }
        square_size += 1;
    }

    ans
}

fn count_squares_with_rotation(grid: &Vec<Vec<bool>>, pos: (usize, usize)) -> i64 {
    let (m, n) = (grid.len(), grid[0].len());
    let (i, j) = pos;

    let mut ans = 0;
    let mut square_size = 1;
    while i + square_size < m && j + square_size < n {
        for rotation in 0..square_size {
            let point_a = grid[i][j + rotation];
            let point_b = grid[i + rotation][j + square_size];
            let point_c = grid[i + square_size - rotation][j];
            let point_d = grid[i + square_size][j + square_size - rotation];
            if point_a && point_b && point_c && point_d {
                ans += 1;
            }
        }
        square_size += 1;
    }

    ans
}

fn part1(input: &str) -> i64 {
    let grid = create_tree_grid(input);
    let (m, n) = (grid.len(), grid[0].len());

    let mut ans = 0;
    for i in 0..m {
        for j in 0..n {
            let has_tree = grid[i][j];
            if has_tree {
                ans += count_squares(&grid, (i, j));
            }
        }
    }

    ans
}

fn part2(input: &str) -> i64 {
    let grid = create_tree_grid(input);
    let (m, n) = (grid.len(), grid[0].len());

    let mut ans = 0;
    for i in 0..m {
        for j in 0..n {
            ans += count_squares_with_rotation(&grid, (i, j));
        }
    }

    ans
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
