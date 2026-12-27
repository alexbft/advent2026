const INPUT: &str = include_str!("../../inputs/day1.txt");

fn solve(input: &str) -> i32 {
    0
}

fn main() {
    println!("{}", solve(INPUT.trim_end()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(solve(""), 0);
    }
}
