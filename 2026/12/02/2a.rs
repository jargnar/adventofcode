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
        dist += (next + 5 - cur) % 6 + 1;
        cur = next;
    }
    dist
}

fn main() {
    let text = include_str!("input.txt");
    println!("{}", solve(&text));
}