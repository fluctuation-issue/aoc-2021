fn brute_force(days: usize, mut fishes: Vec<i32>) -> Vec<i32> {
	let mut next_fishes = Vec::new();

	for _ in 0..days {
		let mut new_fishes_count = 0;

		next_fishes.clear();
		for fish in fishes {
			match fish {
				0 => {
					next_fishes.push(6);
					new_fishes_count += 1
				}
				n => next_fishes.push(n - 1),
			}
		}
		fishes = next_fishes.clone();
		fishes.extend(std::iter::repeat_n(8, new_fishes_count));
	}
	fishes
}

fn hash_map(days: usize, initial_fishes: Vec<i32>) -> std::collections::HashMap<i32, u128> {
	let mut fishes = std::collections::HashMap::<i32, u128>::new();
	for fish in initial_fishes {
		let new_count = match fishes.get(&fish) {
			Some(n) => n + 1,
			None => 1,
		};
		fishes.insert(fish, new_count);
	}

	for _ in 0..days {
		let new_fishes_count = fishes.remove(&0).unwrap_or(0);
		let mut days = fishes.keys().map(Clone::clone).collect::<Vec<_>>();
		days.sort_unstable();
		for key in days {
			let count = fishes.remove(&key);
			if let Some(n) = count {
				fishes.insert(key - 1, n);
			}
		}
		if new_fishes_count > 0 {
			// no fish could be 8
			fishes.insert(8, new_fishes_count);

			// some fish might be 6
			match fishes.get_mut(&6) {
				Some(n) => *n += new_fishes_count,
				None => {
					fishes.insert(6, new_fishes_count);
				}
			}
		}
	}
	fishes
}

fn circle_buffer(days: usize) -> std::io::Result<u128> {
	let mut buffer = [0u128; 9];

	let line = aoc_utils::input::read_lines()?
		.next()
		.expect("did not get any lines")?;
	for n in line.split(',') {
		let counter = n
			.parse::<usize>()
			.expect("fish countdown must be a positive integer");
		buffer[counter] += 1;
	}

	// each day, indexes are shifted by one
	// add the number of new fishes (case 8) to the case 6 (fish with a countdown refreshed)
	for day in 0..days {
		buffer[(day + 7) % 9] += buffer[day % 9];
	}
	Ok(buffer.iter().sum())
}

fn load_fishes() -> std::io::Result<Vec<i32>> {
	let mut lines = aoc_utils::input::read_lines()?;
	let line = lines.next().expect("did not get any line")?;
	Ok(line
		.split(',')
		.filter_map(|number| number.parse::<i32>().ok())
		.collect::<Vec<_>>())
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	const DAYS: usize = 80;

	let fishes = load_fishes()?;
	let fishes = brute_force(DAYS, fishes);
	let circle_buffer_response = circle_buffer(DAYS)?;
	eprintln!("Using brute force: {}", aoc_utils::output::highlight(fishes.len()));
	println!(
		"Using circle buffer: {}",
		aoc_utils::output::highlight(circle_buffer_response)
	);

	Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	const DAYS: usize = 256;

	let fishes = hash_map(DAYS, load_fishes()?);
	let hash_map_sum = fishes.values().sum::<u128>();
	let circle_buffer_response = circle_buffer(DAYS)?;
	eprintln!("Sum: {}", aoc_utils::output::highlight(hash_map_sum));
	println!(
		"Sum with circle buffer: {}",
		aoc_utils::output::highlight(circle_buffer_response)
	);

	Ok(())
}

fn benchmark() -> aoc_utils::Result {
	const DAYS: usize = 512;

	eprintln!("\n\nBENCHMARK");
	let now = std::time::Instant::now();
	let fishes = hash_map(DAYS, load_fishes()?);
	let hash_map_sum = fishes.values().sum::<u128>();
	eprintln!("Time with hashmap: {:?}", now.elapsed());

	let now = std::time::Instant::now();
	let circle_buffer_result = circle_buffer(DAYS)?;
	eprintln!("Time with circle buffer: {:?}", now.elapsed());

	assert_eq!(hash_map_sum, circle_buffer_result);
	Ok(())
}

fn main() -> aoc_utils::Result {
	part_1()?;
	part_2()?;
	benchmark()
}
