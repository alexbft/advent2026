use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day6.txt");

type Graph = HashMap<u32, Vec<u32>>;

fn parse_id(s: &str) -> u32 {
    s.parse().unwrap_or_else(|_| panic!("bad light id: {s:?}"))
}

fn parse_graph(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (from, targets) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("line without dash: {line:?}"));
        let from = parse_id(from);
        for to in targets.split(',').map(parse_id) {
            graph.entry(from).or_default().push(to);
            graph.entry(to).or_default().push(from);
        }
    }
    graph
}

fn untangle_first_line(graph: &Graph, start: &u32, first_edge: &u32) -> Vec<u32> {
    let mut result = vec![*start, *first_edge];
    let mut prev = *start;
    let mut cur = first_edge;
    while graph[cur].len() > 2 {
        let next = graph[cur]
            .iter()
            .find(|&e| *e != prev && graph[e].len() < 4)
            .unwrap();
        result.push(*next);
        prev = *cur;
        cur = next;
    }
    result
}

fn untangle_next_line(graph: &Graph, prev_line: &[u32], start: &u32) -> Vec<u32> {
    let mut result = vec![*start];
    let mut cur = start;
    let mut prev = *start;
    for i in 1..prev_line.len() {
        let next = graph[cur]
            .iter()
            .find(|&e| *e != prev && *e != prev_line[i - 1] && graph[e].contains(&prev_line[i]))
            .unwrap();
        result.push(*next);
        prev = *cur;
        cur = next;
    }
    result
}

fn solve(input: &str) -> u32 {
    let graph = parse_graph(input);
    let (start, start_edges) = graph
        .iter()
        .find(|(_, e)| e.len() == 2)
        .expect("no corners");
    let mut lines: Vec<Vec<u32>> = vec![untangle_first_line(&graph, start, &start_edges[0])];
    let mut next_start = &start_edges[1];
    loop {
        let cur_line = lines.last().unwrap();
        let next_line = untangle_next_line(&graph, cur_line, next_start);
        let corner_edges = &graph[&next_line[0]];
        let right = next_line[1];
        let up = cur_line[0];
        lines.push(next_line);
        if let Some(maybe_next_start) = corner_edges.iter().find(|&&e| e != right && e != up) {
            next_start = maybe_next_start;
        } else {
            break;
        }
    }
    let w = lines[0].len();
    let h = lines.len();
    lines[h / 2][w / 2]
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
        let graph = parse_graph("7-8\n6-9,8");
        assert_eq!(graph.len(), 4);
        assert_eq!(graph[&7], vec![8]);
        assert_eq!(graph[&8], vec![7, 6]);
        assert_eq!(graph[&6], vec![9, 8]);
        assert_eq!(graph[&9], vec![6]);
    }

    #[test]
    fn example() {
        let input = indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "};
        assert_eq!(solve(input), 6);
    }
}
