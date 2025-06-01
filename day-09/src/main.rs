#[derive(Clone)]
struct HeightMap {
	heights: Vec<u8>,
	width: usize,
	height: usize,
}

impl HeightMap {
	#[inline]
	fn are_coordinates_valid(&self, x: usize, y: usize) -> bool {
		x < self.width && y < self.height
	}

	fn neighbours_coordinates(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
		(0..4)
			.filter_map(|i| {
				let x_offset = (((i + 2) % 4) + 1) % 3 - 1;
				let y_offset = (i + 1) % 3 - 1;
				if (x_offset < 0 && x < 1) || (y_offset < 0 && y < 1) {
					return None;
				}
				let x = (x as i32 + x_offset) as usize;
				let y = (y as i32 + y_offset) as usize;
				Some((x, y)).filter(|(x, y)| self.are_coordinates_valid(*x, *y))
			})
			.collect::<Vec<_>>()
	}

	#[inline]
	fn case_at(&self, x: usize, y: usize) -> u8 {
		self.heights[x + y * self.width]
	}

	fn is_minimum(&self, x: usize, y: usize) -> bool {
		self.neighbours_coordinates(x, y)
			.iter()
			.all(|(neighbour_x, neighbour_y)| {
				self.case_at(*neighbour_x, *neighbour_y) > self.case_at(x, y)
			})
	}
}

fn load_height_map(mut lines: aoc_utils::input::Lines) -> aoc_utils::Result<HeightMap> {
	let first_line = lines.next().expect("there must as least be one line");
	let numbers = first_line?
		.chars()
		.filter_map(|n| n.to_digit(10).map(|c| c as u8))
		.collect::<Vec<_>>();
	let width = numbers.len();

	let mut height = 1;
	let mut heights = Vec::new();
	heights.extend(numbers);

	for line in lines {
		let numbers = line?
			.chars()
			.filter_map(|n| n.to_digit(10).map(|c| c as u8))
			.collect::<Vec<_>>();
		assert_eq!(
			numbers.len(),
			width,
			"Each line must have the same number of heights"
		);
		heights.extend(numbers);
		height += 1;
	}

	let height_map = HeightMap {
		heights,
		width,
		height,
	};
	Ok(height_map)
}

fn part_1(height_map: HeightMap) -> u32 {
	let mut risk: u32 = 0;
	for y in 0..height_map.height {
		for x in 0..height_map.width {
			let height = height_map.case_at(x, y);
			if height_map.is_minimum(x, y) {
				let risk_level = height + 1;
				risk += risk_level as u32;
				eprint!("\x1b[1;31m{}\x1b[0m", height);
			} else {
				eprint!("{}", height);
			}
		}
		eprintln!();
	}
	risk
}

fn part_2(height_map: HeightMap) -> usize {
	// get low points
	let mut low_points = Vec::new();
	for y in 0..height_map.height {
		for x in 0..height_map.width {
			if height_map.is_minimum(x, y) {
				low_points.push((x, y));
			}
		}
	}

	// get bassins
	let mut bassins = Vec::new();
	let mut checked_points = Vec::with_capacity(height_map.heights.len());
	// all points except the ones that are 9 are considered not checked
	for i in 0..height_map.heights.len() {
		let checked = height_map.case_at(i % height_map.width, i / height_map.width) == 9;
		checked_points.push(checked);
	}
	for low_point in &low_points {
		let mut bassin = Vec::new();
		let mut points_to_check = vec![(low_point.0, low_point.1)];
		while !points_to_check.is_empty() {
			let new_points = points_to_check
				.into_iter()
				.filter_map(|(x, y)| {
					if checked_points[x + y * height_map.width] {
						return None;
					}
					checked_points[x + y * height_map.width] = true;
					bassin.push((x, y));
					Some(
						height_map
							.neighbours_coordinates(x, y)
							.into_iter()
							.filter(|(neighbour_x, neighbour_y)| {
								!checked_points[neighbour_x + neighbour_y * height_map.width]
							})
							.collect::<Vec<_>>(),
					)
				})
				.flatten()
				.collect::<Vec<_>>();
			points_to_check = new_points;
		}
		bassins.push(bassin);
	}

	bassins.sort_by_key(|bassin| bassin.len());
	bassins.reverse();
	let greatest_bassins = bassins.into_iter().take(3).collect::<Vec<_>>();
	for y in 0..height_map.height {
		for x in 0..height_map.width {
			let bassin_index = greatest_bassins.iter().position(|bassin| {
				bassin
					.iter()
					.any(|(bassin_x, bassin_y)| *bassin_x == x && *bassin_y == y)
			});
			let height = height_map.case_at(x, y);
			match bassin_index {
				Some(index) => {
					let color = 31 + index;
					eprint!("\x1b[1;{}m{}\x1b[0m", color, height);
				}
				None => {
					if height == 9 {
						eprint!("\x1b[1;34m{}\x1b[0m", height);
					} else {
						eprint!("{}", height)
					}
				}
			}
		}
		eprintln!();
	}
	greatest_bassins
		.iter()
		.fold(1, |acc, current| current.len() * acc)
}

fn main() -> aoc_utils::Result {
	let height_map = load_height_map(aoc_utils::input::read_lines()?)?;

	let low_points = part_1(height_map.clone());
	println!("Risk level: {}", aoc_utils::output::highlight(low_points));

	let bassin_sizes = part_2(height_map);
	println!(
		"Bassin sizes: {}",
		aoc_utils::output::highlight(bassin_sizes)
	);
	Ok(())
}
