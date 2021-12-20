use aoc_input::{read_input_lines, read_input_lines_to_vec};

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	const BITS_COUNT: usize = 12;

	let mut bits = [0; BITS_COUNT]; // count the number of ones
	let mut total = 0;
	for line in read_input_lines()? {
		let line = line?;
		let current = i32::from_str_radix(&line, 2)?;

		total += 1;
		for bit_position in 0..BITS_COUNT {
			if (current >> bit_position) & 1 == 1 {
				bits[bit_position] += 1;
			}
		}
	}

	let mut gamma = 0;
	for (bit_position, count) in bits.iter().enumerate() {
		if *count > total - *count {
			gamma |= 1 << bit_position;
		}
	}
	let epsilon = !gamma & ((1 << BITS_COUNT) - 1);

	println!("{} {}\nresult: {}", gamma, epsilon, gamma * epsilon);

	Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	let numbers = read_input_lines_to_vec()?;

	let oxygen_generator_rating = find_rate(numbers.iter().collect(), filter_oxygen_generator_rating).expect("can not find O2");
	let co2_scrubber_rating = find_rate(numbers.iter().collect(), filter_co2_scrubber_rating).expect("can not find co2");
	let o2 = i32::from_str_radix(oxygen_generator_rating, 2).expect("o2 is not an integer");
	let co2 = i32::from_str_radix(co2_scrubber_rating, 2).expect("co2 is not an integer");
	println!("o2: {} / co2: {}\nresult: {}", o2, co2, o2 * co2);

	Ok(())
}

fn find_rate<F: Fn(Vec<&String>, usize) -> Vec<&String>>(mut numbers: Vec<&String>, f: F) -> Option<&String> {
	let mut digit = 0;
	while numbers.len() > 1 {
		numbers = f(numbers, digit);
		digit += 1;
	}
	if numbers.is_empty() {
		None
	} else {
		Some(numbers[0])
	}
}

fn filter_oxygen_generator_rating(numbers: Vec<&String>, digit_position: usize) -> Vec<&String> {
	let ones = numbers.iter().filter(|number| number.chars().nth(digit_position) == Some('1')).count();
	let digit_to_keep = Some(if ones >= numbers.len() - ones { '1' } else { '0' });
	numbers.into_iter().filter(|number| number.chars().nth(digit_position) == digit_to_keep).collect()
}

fn filter_co2_scrubber_rating(numbers: Vec<&String>, digit_position: usize) -> Vec<&String> {
	let zeros = numbers.iter().filter(|number| number.chars().nth(digit_position) == Some('0')).count();
	let digit_to_keep = Some(if zeros <= numbers.len() - zeros { '0' } else { '1' });
	numbers.into_iter().filter(|number| number.chars().nth(digit_position) == digit_to_keep).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
}
