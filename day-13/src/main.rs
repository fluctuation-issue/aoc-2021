use std::str::FromStr;

#[derive(Clone)]
enum Fold {
	Horizontal(u32),
	Vertical(u32),
}

impl std::fmt::Display for Fold {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Horizontal(y) => write!(f, "Fold along horizontal line with y: {}", y),
			Self::Vertical(x) => write!(f, "Fold along horizontal line with x: {}", x),
		}
	}
}

#[derive(Eq, PartialEq, Clone, Hash, Debug)]
struct Point {
	x: u32,
	y: u32,
}

impl std::cmp::Ord for Point {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		let y_cmp = self.y.cmp(&other.y);
		match y_cmp {
			std::cmp::Ordering::Equal => self.x.cmp(&other.x),
			_ => y_cmp,
		}
	}
}

impl std::cmp::PartialOrd for Point {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Debug)]
enum PointParseError {
	MissingX,
	MissingY,
	InvalidNumber(std::num::ParseIntError),
}

impl std::fmt::Display for PointParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::MissingX => write!(f, "The field x is missing"),
			Self::MissingY => write!(f, "The field y is missing"),
			Self::InvalidNumber(error) => write!(f, "Invalid number: {}", error),
		}
	}
}

impl std::error::Error for PointParseError {}

impl std::str::FromStr for Point {
	type Err = PointParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut components = text.split(',');
		let x = match components.next() {
			Some(x) => match x.parse::<u32>() {
				Ok(x) => x,
				Err(error) => return Err(Self::Err::InvalidNumber(error)),
			},
			None => return Err(Self::Err::MissingX),
		};
		let y = match components.next() {
			Some(y) => match y.parse::<u32>() {
				Ok(y) => y,
				Err(error) => return Err(Self::Err::InvalidNumber(error)),
			},
			None => return Err(Self::Err::MissingY),
		};
		Ok(Point { x, y })
	}
}

#[derive(Clone)]
struct Instructions {
	width: usize,
	height: usize,
	points: Vec<Point>,
	folds: Vec<Fold>,
}

impl std::fmt::Display for Instructions {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let mut x = 0;
		let mut y: usize = 0;
		for point in &self.points {
			while y < point.y as usize {
				while x < self.width {
					write!(f, ".")?;
					x += 1;
				}
				y += 1;
				x = 0;
				writeln!(f)?;
			}
			while x < point.x as usize {
				write!(f, ".")?;
				x += 1;
			}
			x += 1;
			write!(f, "#")?;
		}
		while y < self.height {
			while x < self.width {
				x += 1;
				write!(f, ".")?;
			}
			writeln!(f)?;
			x = 0;
			y += 1;
		}
		for fold in &self.folds {
			writeln!(f, "{}", fold)?;
		}
		Ok(())
	}
}

impl Instructions {
	fn fold(&mut self) -> bool {
		if self.folds.is_empty() {
			return false;
		}

		let mut new_points: std::collections::HashSet<Point> =
			self.points.clone().into_iter().collect();
		let fold = self.folds.remove(0);
		match fold {
			Fold::Horizontal(y) => {
				new_points = new_points
					.into_iter()
					.map(|point| Point {
						x: point.x,
						y: if point.y < y {
							point.y
						} else {
							2 * y - point.y
						},
					})
					.collect()
			}
			Fold::Vertical(x) => {
				new_points = new_points
					.into_iter()
					.map(|point| Point {
						x: if point.x < x {
							point.x
						} else {
							2 * x - point.x
						},
						y: point.y,
					})
					.collect()
			}
		}
		self.points = new_points.into_iter().collect();
		self.points.sort();
		self.width = self
			.points
			.iter()
			.map(|point| point.x)
			.max()
			.expect("can not get the grid width") as usize
			+ 1;
		self.height = self
			.points
			.iter()
			.map(|point| point.y)
			.max()
			.expect("can not get the grid height") as usize
			+ 1;

		!self.folds.is_empty()
	}
}

fn load_instructions(
	lines: aoc_utils::input::Lines,
) -> Result<Instructions, Box<dyn std::error::Error>> {
	let mut folds = Vec::new();
	let mut points = Vec::new();
	let mut read_folds = false;

	for line in lines {
		let line = line?;
		if line.is_empty() {
			read_folds = true;
		} else if read_folds {
			let components = line.split('=').collect::<Vec<_>>();
			assert_eq!(
				components.len(),
				2,
				"Fold instruction can only contain one equal sign '='"
			);
			let coordinate = components[1]
				.parse::<u32>()
				.expect("Fold value must be an integer");
			if components[0].ends_with('y') {
				folds.push(Fold::Horizontal(coordinate));
			} else {
				folds.push(Fold::Vertical(coordinate));
			}
		} else {
			points.push(Point::from_str(&line)?);
		}
	}
	let width = points
		.iter()
		.map(|point| point.x)
		.max()
		.expect("can not get the grid width") as usize
		+ 1;
	let height = points
		.iter()
		.map(|point| point.y)
		.max()
		.expect("can not get the grid height") as usize
		+ 1;
	points.sort();

	Ok(Instructions {
		width,
		height,
		points,
		folds,
	})
}

fn part_1(mut instructions: Instructions) -> usize {
	eprintln!("{}", instructions);
	instructions.fold();
	eprintln!("{}", instructions);
	instructions.points.len()
}

fn part_2(mut instructions: Instructions) {
	eprintln!("{}", instructions);
	while instructions.fold() {}
	println!("{}", instructions);
}

fn main() -> aoc_utils::Result {
	let instructions = load_instructions(aoc_utils::input::read_lines()?)?;
	let number_of_points = part_1(instructions.clone());
	println!(
		"Number of points: {}",
		aoc_utils::output::highlight(number_of_points)
	);

	part_2(instructions);
	Ok(())
}
