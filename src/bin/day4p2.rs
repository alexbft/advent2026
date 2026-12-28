use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/day4.txt");

fn check_pattern(s: &str, n: usize) -> bool {
    let mut pat: Vec<char> = s[..n].chars().collect();
    let mut i = n;
    while i < s.len() {
        let cur = &s[i..(i + n).min(s.len())];
        for (j, c) in cur.chars().enumerate() {
            if c == '?' {
                continue;
            }
            if pat[j] == '?' {
                pat[j] = c;
            }
            if pat[j] != c {
                return false;
            }
        }
        i += n;
    }
    true
}

fn solve(input: &str) -> usize {
    let line = input.lines().join("");
    for n in 1..=line.len() {
        if check_pattern(&line, n) {
            // println!("{} {}", line, n);
            return n;
        }
    }
    0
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
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};
        assert_eq!(solve(input), 16);
    }

    #[test]
    fn test1() {
        let input = indoc! {"
            ?x?ax?bx?
        "};
        assert_eq!(solve(input), 6);
    }

    #[test]
    fn test2() {
        let input = indoc! {"
            abcde
        "};
        assert_eq!(solve(input), 5);
    }
}
