const INPUT: &str = include_str!("../../inputs/day2.txt");

fn solve(input: &str) -> usize {
    let mut pos = 0;
    for c in input.chars() {
        let cur = pos % 6;
        let next = "roygbv".find(c).expect("unknown char");
        let dist = if next > cur { next - cur } else { next + 6 - cur };
        pos += dist;
    }
    pos
}

fn main() {
    println!("{}", solve(INPUT.trim_end()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(solve("obbvb"), 16);
    }
}
