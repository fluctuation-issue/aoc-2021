#[derive(Clone)]
struct Grid {
	width: usize,
	height: usize,
	cases: Vec<u32>,
}

impl Grid {
	#[inline]
	fn coordinates_valid(&self, x: usize, y: usize) -> bool {
		x < self.width && y < self.height
	}

	fn neighbour_coordinates(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
		(0..9)
			.filter_map(|i| {
				if i == 4 {
					return None;
				}
				let x_offset = i % 3;
				let y_offset = i / 3;
				if (x_offset < 1 && x < 1) || (y_offset < 1 && y < 1) {
					return None;
				}
				let coordinates = (x + x_offset - 1, y + y_offset - 1);
				if !self.coordinates_valid(coordinates.0, coordinates.1) {
					None
				} else {
					Some(coordinates)
				}
			})
			.collect()
	}

	/// Return the number of flashes in this step.
	fn step(&mut self) -> usize {
		let mut number_of_flashes = 0;
		let mut next = self.cases.iter().map(|i| i + 1).collect::<Vec<_>>();
		let mut flashed = next.iter().map(|_| false).collect::<Vec<_>>();
		let mut to_flash = next
			.iter()
			.enumerate()
			.filter_map(|(i, level)| if *level > 9 { Some(i) } else { None })
			.collect::<Vec<_>>();
		while !to_flash.is_empty() {
			let mut new_to_flash = Vec::new();
			number_of_flashes += to_flash.len();
			for current_to_flash in &to_flash {
				next[*current_to_flash] = 0;
				flashed[*current_to_flash] = true;
				let x = *current_to_flash % self.width;
				let y = *current_to_flash / self.height;
				for neighbour in self.neighbour_coordinates(x, y) {
					let neighbour_index = neighbour.0 + neighbour.1 * self.width;
					if !flashed[neighbour_index] {
						match next[neighbour_index] {
							9 => {
								new_to_flash.push(neighbour_index);
								next[neighbour_index] = 0;
							}
							level => next[neighbour_index] = level + 1,
						}
					}
				}
			}
			to_flash = new_to_flash;
		}
		self.cases = next;
		number_of_flashes
	}
}

impl std::fmt::Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for (i, case) in self.cases.iter().enumerate() {
			if *case == 0 {
				write!(f, "\x1b[1;31m{}\x1b[0m", case)?;
			} else {
				write!(f, "{}", case)?;
			}

			if i % self.width == self.width - 1 {
				writeln!(f)?;
			}
		}
		Ok(())
	}
}

fn read_octopuses(lines: &[String]) -> aoc_utils::Result<Grid> {
	let mut result = Vec::new();
	let grid = lines
		.iter()
		.map(|line| {
			line.chars()
				.filter_map(|character| character.to_digit(10))
				.collect::<Vec<_>>()
		})
		.collect::<Vec<_>>();
	assert!(!grid.is_empty(), "must provided at least one line");

	for line in &grid {
		result.extend(line);
	}
	Ok(Grid {
		width: grid[0].len(),
		height: grid.len(),
		cases: result,
	})
}

fn part_1(mut grid: Grid) -> usize {
	pub const STEPS: usize = 100;
	let mut result = 0;
	eprintln!("Before any steps\n{}", grid);
	for step in 0..STEPS {
		result += grid.step();
		if step < 10 || step % 10 == 9 {
			eprintln!("Step {}\n{}", step + 1, grid);
		}
	}
	result
}

fn part_2(mut grid: Grid) -> usize {
	let mut step = 0;
	eprintln!("Before any steps\n{}", grid);
	loop {
		step += 1;
		if step < 10 || step % 10 == 9 {
			eprintln!("Step {}\n{}", step + 1, grid);
		}
		let flashes = grid.step();
		if flashes == grid.width * grid.height {
			break;
		}
	}
	step
}

fn main() -> aoc_utils::Result {
	let grid = read_octopuses(&aoc_utils::input::read_lines_to_vec()?)?;

	let flashes = part_1(grid.clone());
	println!("Flashes: {}", aoc_utils::output::highlight(flashes));

	let step = part_2(grid);
	println!(
		"Synchronized flashes: {}",
		aoc_utils::output::highlight(step)
	);

	Ok(())
}
