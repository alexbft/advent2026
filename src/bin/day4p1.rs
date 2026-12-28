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
    let mut answer = 0;
    for line in input.lines() {
        for n in 1..=line.len() {
            if check_pattern(line, n) {
                // println!("{} {}", line, n);
                answer += n;
                break;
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
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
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
