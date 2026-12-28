const INPUT: &str = include_str!("../../inputs/day3.txt");

fn solve(input: &str) -> usize {
    let mut answer = 0;
    let chars: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let width: i32 = chars[0].len() as i32;
    let height: i32 = chars.len() as i32;
    /*
    ......
    ....1.
    .0....
    ......
    .....3
    ..2...
    ......
     */
    for y0 in 0..height {
        for x0 in 0..width {
            if chars[y0 as usize][x0 as usize] == '#' {
                for y1 in 0..=y0 {
                    for x1 in (x0 + 1)..width {
                        if chars[y1 as usize][x1 as usize] == '#' {
                            let dx = x1 - x0;
                            let dy = y1 - y0;
                            let x2 = x0 - dy;
                            let y2 = y0 + dx;
                            let x3 = x1 - dy;
                            let y3 = y1 + dx;
                            if x2 >= 0
                                && x2 < width
                                && y2 >= 0
                                && y2 < height
                                && x3 >= 0
                                && x3 < width
                                && y3 >= 0
                                && y3 < height
                                && chars[y2 as usize][x2 as usize] == '#'
                                && chars[y3 as usize][x3 as usize] == '#'
                            {
                                answer += 1;
                            }
                        }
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
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};
        assert_eq!(solve(input), 196);
    }
}
