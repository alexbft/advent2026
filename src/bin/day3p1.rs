use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("../../inputs/day3.txt");

fn solve(input: &str) -> usize {
    let mut answer = 0;
    let mut expectations = HashMap::new();
    let empty = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        let line_exp = expectations.get(&y).unwrap_or(&empty).clone();
        for (x0, c0) in line.chars().enumerate() {
            if c0 == '#' {
                for (d, c1) in line[(x0 + 1)..].chars().enumerate() {
                    if c1 == '#' {
                        let x1 = x0 + d + 1;
                        if line_exp.contains(&(x0, x1)) {
                            answer += 1;
                        }
                        let y1 = y + d + 1;
                        expectations
                            .entry(y1)
                            .or_insert(HashSet::new())
                            .insert((x0, x1));
                    }
                }
            }
        }
    }
    answer
}

fn main() {
    println!("{}", solve(INPUT.trim_end()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn example() {
        let input = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};
        assert_eq!(solve(input), 30);
    }
}
