fn solve(input: &str) -> u64 {
    let mut n: u64 = 0;
    let mut last: u64 = 6;

    for b in input.bytes() {
        let val = match b {
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            b'r' => 6,
            _ => continue,
        };

        n += 1;
        if val < last {
            last = val;
        }
    }

    6 * n - (6 - last)
}

fn main() {
    let text = include_str!("input.txt");
    println!("{}", solve(&text));
}