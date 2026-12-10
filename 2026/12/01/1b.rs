fn main() {
	let text = include_str!("input.txt");
	let mut c = [0usize; 1000];
	for tok in text.split_whitespace() {
		let n: usize = tok.parse().unwrap();
		c[n] += 1;
	}

	let mut p = 1i64;
	for _ in 0..3 {
		let least = (0..1000)
			.filter(|&i| c[i] > 0)
			.min_by_key(|&i| (c[i], i))
			.unwrap();

		p *= least as i64;
		c[least] = 0;
	}

	println!("{p}");
}
