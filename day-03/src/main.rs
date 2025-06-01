fn part_1(binary_numbers: &[String]) -> i32 {
	let bits_count = binary_numbers[0].len();

	let mut bits = vec![0; bits_count]; // count the number of ones
	let mut total = 0;
	for binary_number in binary_numbers {
		let current = i32::from_str_radix(binary_number, 2).unwrap();

		total += 1;
		for (bit_position, current_bit) in bits.iter_mut().enumerate() {
			if (current >> bit_position) & 1 == 1 {
				*current_bit += 1;
			}
		}
	}

	let mut gamma = 0;
	for (bit_position, count) in bits.iter().enumerate() {
		if *count > total - *count {
			gamma |= 1 << bit_position;
		}
	}
	let epsilon = !gamma & ((1 << bits_count) - 1);
	eprintln!(
		"gamma {} epsilon {}",
		aoc_utils::output::highlight_soft(gamma),
		aoc_utils::output::highlight_soft(epsilon)
	);
	gamma * epsilon
}

fn part_2(binary_numbers: &[String]) -> i32 {
	let oxygen_generator_rating = find_rate(
		binary_numbers.iter().collect(),
		filter_oxygen_generator_rating,
	)
	.expect("can not find O2");
	let co2_scrubber_rating =
		find_rate(binary_numbers.iter().collect(), filter_co2_scrubber_rating)
			.expect("can not find co2");
	let o2 = i32::from_str_radix(oxygen_generator_rating, 2).expect("o2 is not an integer");
	let co2 = i32::from_str_radix(co2_scrubber_rating, 2).expect("co2 is not an integer");
	o2 * co2
}

fn find_rate<F: Fn(Vec<&String>, usize) -> Vec<&String>>(
	mut numbers: Vec<&String>,
	f: F,
) -> Option<&String> {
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
	let ones = numbers
		.iter()
		.filter(|number| number.chars().nth(digit_position) == Some('1'))
		.count();
	let digit_to_keep = Some(if ones >= numbers.len() - ones {
		'1'
	} else {
		'0'
	});
	numbers
		.into_iter()
		.filter(|number| number.chars().nth(digit_position) == digit_to_keep)
		.collect()
}

fn filter_co2_scrubber_rating(numbers: Vec<&String>, digit_position: usize) -> Vec<&String> {
	let zeros = numbers
		.iter()
		.filter(|number| number.chars().nth(digit_position) == Some('0'))
		.count();
	let digit_to_keep = Some(if zeros <= numbers.len() - zeros {
		'0'
	} else {
		'1'
	});
	numbers
		.into_iter()
		.filter(|number| number.chars().nth(digit_position) == digit_to_keep)
		.collect()
}

fn main() -> aoc_utils::Result {
	let binary_numbers = aoc_utils::input::read_lines_to_vec()?;
	let power_consumption = part_1(&binary_numbers);
	println!(
		"submarine power consumption: {}",
		aoc_utils::output::highlight(power_consumption)
	);
	let life_support_rating = part_2(&binary_numbers);
	println!(
		"submarine power consumption: {}",
		aoc_utils::output::highlight(life_support_rating)
	);
	Ok(())
}
