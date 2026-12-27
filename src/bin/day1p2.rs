use std::collections::HashMap;
use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/day1.txt");

fn solve(input: &str) -> i32 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().expect("int");
        *counts.entry(num).or_insert(0) += 1;
    }
    counts.iter().k_smallest_by_key(3, |(_, v)| *v).map(|(&k, _)| k).product()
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
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "};
        assert_eq!(solve(input), 193050);
    }
}
