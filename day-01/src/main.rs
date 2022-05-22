fn part_1(numbers: &[i64]) -> usize {
	numbers
		.windows(2)
		.filter(|window| window[1] > window[0])
		.count()
}

fn part_2(numbers: &[i64]) -> usize {
	const SLIDING_SIZE: usize = 3;

	let mut increase_count = 0;
	let mut buffer = Vec::new();

	for number in numbers {
		if buffer.len() + 1 > SLIDING_SIZE {
			if number > buffer[0] {
				increase_count += 1;
			}
			buffer.remove(0);
		}
		buffer.push(number);
	}
	increase_count
}

fn parse_numbers(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<i64>> {
	lines.map(|line| Ok(line?.parse::<i64>()?)).collect()
}

fn main() -> aoc_utils::Result {
	let numbers = parse_numbers(aoc_utils::input::read_lines()?)?;
	let increase = part_1(&numbers);
	println!(
		"{} measurements have increased",
		aoc_utils::output::highlight(increase)
	);

	let increase = part_2(&numbers);
	println!(
		"{} measurements have increased using 3-measurement windows",
		aoc_utils::output::highlight(increase)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{parse_numbers, part_1};

	#[test]
	fn example_part_1() {
		let _ = aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&parse_numbers(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			7,
		);
	}
}
