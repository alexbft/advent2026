use std::collections::HashSet;

const INPUT: &str = include_str!("../../inputs/day5.txt");

#[derive(Debug, PartialEq)]
enum Button {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

impl Button {
    fn apply_to(&self, state: i32) -> i32 {
        match *self {
            Button::Append(a) => state * 10 + a,
            Button::Mul(a) => state * a,
            Button::Div(a) => state / a,
            Button::Replace(from, to) => state
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{state:o}").parse().unwrap(),
            Button::Backspace => state / 10,
        }
    }
}

fn parse_digit(s: &str) -> i32 {
    s.parse().unwrap()
}

fn parse_button(s: &str) -> Button {
    match s {
        "oct" => Button::Oct,
        "bksp" => Button::Backspace,
        _ => {
            if let Some((from, to)) = s.split_once("->") {
                Button::Replace(parse_digit(from), parse_digit(to))
            } else if let Some(n) = s.strip_prefix('*') {
                Button::Mul(parse_digit(n))
            } else if let Some(n) = s.strip_prefix('/') {
                Button::Div(parse_digit(n))
            } else {
                Button::Append(parse_digit(s))
            }
        }
    }
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line.split_whitespace()
        .map(|token| {
            let inner = token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .unwrap_or_else(|| panic!("button without brackets: {token}"));
            parse_button(inner)
        })
        .collect()
}

fn visit_rec(state: i32, buttons: &[Button], reach: &mut HashSet<i32>) {
    if reach.contains(&state) {
        return;
    }
    reach.insert(state);
    for button in buttons {
        let new_state = button.apply_to(state);
        if new_state < 10000 {
            visit_rec(new_state, buttons, reach);
        }
    }
}

fn solve(input: &str) -> i32 {
    let buttons = parse_buttons(input);
    let mut reach = HashSet::new();
    visit_rec(0, &buttons, &mut reach);
    reach.iter().sum()
}

fn main() {
    println!("{}", solve(INPUT.trim_end()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn parse() {
        assert_eq!(
            parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn example() {
        let input = indoc! {"
            [9] [*9] [/2] [1->9] [oct] [bksp]
        "};
        assert_eq!(solve(input), 35332647);
    }
}
