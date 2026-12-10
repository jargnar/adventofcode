use std::cmp::Reverse;

fn main() {
	let text = include_str!("input.txt");
	let mut c = [0usize; 1000];
	for tok in text.split_whitespace() {
		let n: usize = tok.parse().unwrap();
		c[n] += 1;
	}

	let mut p = 1i64;
	for _ in 0..3 {
		let most = (0..1000)
			.max_by_key(|&i| (c[i], Reverse(i)))
			.unwrap();
		p *= most as i64;
		c[most] = 0;
	}

	println!("{p}");
}
