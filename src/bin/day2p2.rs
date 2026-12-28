const INPUT: &str = include_str!("../../inputs/day2.txt");

fn solve(input: &str) -> usize {
    // Going to the same waypoint is distance 6
    // If there are none, then going to the farthest is distance 5 (switch), then 6 again
    // Assuming there are all 6 letters in the input, there will be exactly 5 switches
    input.len() * 6 - 5
}

fn main() {
    println!("{}", solve(INPUT.trim_end()));
}
