pub fn part_1(lines: &[String]) -> u64 {
	solve(lines, true)
}

pub fn part_2(lines: &[String]) -> u64 {
	solve(lines, false)
}

fn solve(lines: &[String], is_part_1: bool) -> u64 {
	let (div1, div26) = get_relevant_adds(lines);
	let model_no = get_model_no(&div1, &div26, is_part_1);
	eprintln!("DIV01: {:?}", div1);
	eprintln!("DIV26: {:?}", div26);
	eprintln!("model_no: {:?}", model_no);
	model_no
		.iter()
		.fold(0, |acc, &current| acc * 10 + current as u64)
}

fn get_relevant_adds(lines: &[String]) -> (Vec<Option<i16>>, Vec<Option<i16>>) {
	let (mut div1, mut div26) = (Vec::<Option<i16>>::new(), Vec::<Option<i16>>::new());
	let mut i = 0;
	while i < lines.len() {
		if lines[i + 4].split_whitespace().nth(2) == Some("1") {
			div1.push(
				lines[i + 15]
					.split_whitespace()
					.nth(2)
					.and_then(|s| s.parse::<i16>().ok()),
			);
			div26.push(None);
		} else {
			div1.push(None);
			div26.push(
				lines[i + 5]
					.split_whitespace()
					.nth(2)
					.and_then(|s| s.parse::<i16>().ok()),
			);
		}
		i += 18;
	}
	(div1, div26)
}

fn get_model_no(div1: &[Option<i16>], div26: &[Option<i16>], is_part_1: bool) -> [i16; 14] {
	let mut model_no = [0i16; 14];
	let mut stack = Vec::new();
	let start_digit = if is_part_1 { 9 } else { 1 };
	for (i, dividors) in div1.iter().copied().zip(div26.iter().copied()).enumerate() {
		let (a, b) = dividors;
		if let Some(a) = a {
			stack.push((i, a));
		} else {
			let (ia, a) = stack.pop().unwrap();
			let diff = a + b.unwrap_or(0);
			if is_part_1 {
				model_no[ia] = std::cmp::min(start_digit, start_digit - diff);
				model_no[i] = std::cmp::min(start_digit, start_digit + diff);
			} else {
				model_no[ia] = std::cmp::max(start_digit, start_digit - diff);
				model_no[i] = std::cmp::max(start_digit, start_digit + diff);
			}
		}
	}
	model_no
}
