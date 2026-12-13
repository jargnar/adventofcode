fn solve(input: &str) -> u64 {
    let (mut cur, mut dist) = (0u64, 0u64);
    for b in input.bytes() {
        let next = match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => continue,
        };
        let mut step = (next + 6 - cur) % 6;
        if step == 0 {
            step = 6;
        }
        dist += step;
    }
    dist
}

fn main() {
    let text = include_str!("input.txt");
    println!("{}", solve(&text));
}