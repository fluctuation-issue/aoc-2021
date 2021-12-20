use aoc_input::read_input_lines;

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	let mut increase_count = 0;

	let mut previous = i64::MAX;

	for line in read_input_lines()? {
		let line = line?;
		let depth = line.parse::<i64>().unwrap();

		if depth > previous {
			increase_count += 1;
		}
		previous = depth;
	}
	println!("Number of increases: {}", increase_count);
	Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	const SLIDING_SIZE: usize = 3;

	let mut increase_count = 0;
	let mut buffer = Vec::new();

	let numbers = read_input_lines()?.filter_map(|line| Some(line.ok()?.parse::<i64>().ok()?));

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
}
