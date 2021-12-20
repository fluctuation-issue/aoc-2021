fn solve_part_1(lines: aoc_utils::Lines) -> aoc_utils::Result<i64> {
	let mut increase_count = 0;

	let mut previous = i64::MAX;

	for line in lines {
		let line = line?;
		let depth = line.parse::<i64>().unwrap();

		if depth > previous {
			increase_count += 1;
		}
		previous = depth;
	}
	println!("Number of increases: {}", increase_count);
	Ok(increase_count)
}

fn part_1(lines: aoc_utils::Lines) -> aoc_utils::Result {
	solve_part_1(lines)?;
	Ok(())
}

fn part_2(lines: aoc_utils::Lines) -> aoc_utils::Result {
	const SLIDING_SIZE: usize = 3;

	let mut increase_count = 0;
	let mut buffer = Vec::new();

	let numbers = lines.filter_map(|line| Some(line.ok()?.parse::<i64>().ok()?));

	for number in numbers {
		if buffer.len() + 1 > SLIDING_SIZE {
			if number > buffer[0] {
				increase_count += 1;
			}
			buffer.remove(0);
		}
		buffer.push(number);
	}
	println!("Number of increases: {}", increase_count);
	Ok(())
}

fn main() -> aoc_utils::Result {
	aoc_utils::run(part_1, part_2)
}

#[cfg(test)]
mod tests {
	use super::solve_part_1;
	#[test]
	fn example_part_1() {
		let _ = aoc_utils::test::assert_solution_from_example(solve_part_1, aoc_utils::test::ExampleInputFilePath::Default, 7);
	}
}
