use std::collections::HashMap;
use std::str::FromStr;

pub struct Lines(Vec<Line>);

pub fn part_1(lines: &Lines) -> usize {
	let lines = lines
		.0
		.iter()
		.filter(|line| line.is_vertical() || line.is_horizontal())
		.collect::<Vec<_>>();

	eprintln!("This is part 1!");

	let mut points = HashMap::<Point, i32>::new();

	for line in lines {
		eprint!("{}\t\t", line);
		for point in line.points() {
			eprint!("{}\t", point);
			let new_number = points.get(&point).map(|n| n + 1).unwrap_or(1);
			points.insert(point, new_number);
		}
		eprintln!();
	}

	let overlaps = points.values().filter(|n| *n > &1).count();

	eprintln!("\nThe diagram:");
	let diagram = Diagram(points);
	eprintln!("{}", diagram);
	overlaps
}

pub fn part_2(lines: &Lines) -> usize {
	eprintln!("This is part 2!");

	let mut points = HashMap::<Point, i32>::new();

	for line in &lines.0 {
		eprint!("{}\t\t", line);
		for point in line.points() {
			eprint!("{}\t", point);
			let new_number = points.get(&point).map(|n| n + 1).unwrap_or(1);
			points.insert(point, new_number);
		}
		eprintln!();
	}

	let overlaps = points.values().filter(|n| *n > &1).count();

	eprintln!("\nThe diagram:");
	let diagram = Diagram(points);
	eprintln!("{}", diagram);
	overlaps
}

#[derive(Hash, Eq, PartialEq)]
struct Point {
	x: i32,
	y: i32,
}

#[derive(Debug)]
enum ParsePointError {
	MissingX,
	MissingY,
	NotAnInteger(std::num::ParseIntError),
}

struct Line {
	origin: Point,
	destination: Point,
}

#[derive(Debug)]
enum ParseLineError {
	MissingOrigin,
	MissingDestination,
	ParsePoint(ParsePointError),
}

impl TryFrom<aoc_utils::input::Lines> for Lines {
	type Error = Box<dyn std::error::Error>;
	fn try_from(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Self> {
		let lines = lines
			.into_iter()
			.map(|line| {
				line.map_err(|error| error.into())
					.and_then(|line| line.parse::<Line>().map_err(|error| error.into()))
			})
			.collect::<Result<Vec<Line>, Box<dyn std::error::Error>>>()?;
		Ok(Self(lines))
	}
}

impl std::fmt::Display for ParsePointError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::MissingX => write!(f, "parse point error: x is missing"),
			Self::MissingY => write!(f, "parse point error: y is missing"),
			Self::NotAnInteger(parse_int_error) => {
				write!(f, "parse point error: parse int = {}", parse_int_error)
			}
		}
	}
}

impl std::error::Error for ParsePointError {}

impl std::fmt::Display for ParseLineError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::MissingOrigin => write!(f, "parse line error: origin is missing"),
			Self::MissingDestination => write!(f, "parse line error: destination is missing"),
			Self::ParsePoint(parse_point_error) => {
				write!(f, "parse line error: parse point = {}", parse_point_error)
			}
		}
	}
}

impl std::error::Error for ParseLineError {}

struct Diagram(HashMap<Point, i32>);

impl FromStr for Point {
	type Err = ParsePointError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut coordinates = text.split(',');
		let x = match coordinates.next() {
			Some(x) => match x.parse::<i32>() {
				Ok(x) => x,
				Err(error) => return Err(Self::Err::NotAnInteger(error)),
			},
			None => return Err(Self::Err::MissingX),
		};
		let y = match coordinates.next() {
			Some(y) => match y.parse::<i32>() {
				Ok(y) => y,
				Err(error) => return Err(Self::Err::NotAnInteger(error)),
			},
			None => return Err(Self::Err::MissingY),
		};
		Ok(Self { x, y })
	}
}

impl std::fmt::Display for Point {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Point x: {}, y: {}", self.x, self.y)
	}
}

impl FromStr for Line {
	type Err = ParseLineError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut points = text.split(" -> ");
		let origin = match points.next() {
			Some(origin) => match origin.parse::<Point>() {
				Ok(point) => point,
				Err(error) => return Err(Self::Err::ParsePoint(error)),
			},
			None => return Err(Self::Err::MissingOrigin),
		};
		let destination = match points.next() {
			Some(destination) => match destination.parse::<Point>() {
				Ok(point) => point,
				Err(error) => return Err(Self::Err::ParsePoint(error)),
			},
			None => return Err(Self::Err::MissingDestination),
		};
		Ok(Self {
			origin,
			destination,
		})
	}
}

impl std::fmt::Display for Line {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"Line from {}, {} to {}, {}",
			self.origin.x, self.origin.y, self.destination.x, self.destination.y
		)
	}
}

impl Line {
	fn is_horizontal(&self) -> bool {
		self.origin.y == self.destination.y
	}

	fn is_vertical(&self) -> bool {
		self.origin.x == self.destination.x
	}

	fn points(&self) -> Vec<Point> {
		if self.is_vertical() {
			(std::cmp::min(self.origin.y, self.destination.y)
				..std::cmp::max(self.origin.y, self.destination.y) + 1)
				.map(|y| Point {
					x: self.origin.x,
					y,
				})
				.collect::<Vec<Point>>()
		} else if self.is_horizontal() {
			(std::cmp::min(self.origin.x, self.destination.x)
				..std::cmp::max(self.origin.x, self.destination.x) + 1)
				.map(|x| Point {
					x,
					y: self.origin.y,
				})
				.collect::<Vec<Point>>()
		} else {
			// the line is assumed to be at at 45 degrees angle
			let vertical_up = match self.origin.y.cmp(&self.destination.y) {
				std::cmp::Ordering::Greater => true, // top-left corner is the origin
				std::cmp::Ordering::Less => false,
				std::cmp::Ordering::Equal => panic!("lines can not have the same ordinate since horizontal lines already have been delt with"),
			};
			// reverse vertical up if abscissa need to be swaped
			let (vertical_up, start_y) = match self.origin.x.cmp(&self.destination.x) {
				std::cmp::Ordering::Greater => (!vertical_up, self.destination.y),
				std::cmp::Ordering::Less => (vertical_up, self.origin.y),
				std::cmp::Ordering::Equal => panic!("lines can not have the same abscissa since vertical lines already have been delt with"),
			};
			(std::cmp::min(self.origin.x, self.destination.x)
				..std::cmp::max(self.origin.x, self.destination.x) + 1)
				.enumerate()
				.map(|(i, x)| Point {
					x,
					y: start_y + if vertical_up { -(i as i32) } else { i as i32 },
				})
				.collect::<Vec<Point>>()
		}
	}
}

impl std::fmt::Display for Diagram {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let min_x = self.0.keys().map(|point| point.x).min().unwrap_or_default();
		let min_y = self.0.keys().map(|point| point.y).min().unwrap_or_default();
		let max_x = self.0.keys().map(|point| point.x).max().unwrap_or_default();
		let max_y = self.0.keys().map(|point| point.y).max().unwrap_or_default();

		for y in min_y..(max_y + 1) {
			for x in min_x..(max_x + 1) {
				match self.0.get(&Point { x, y }) {
					Some(n) => write!(f, "{}", n)?,
					None => write!(f, ".")?,
				}
			}
			writeln!(f)?
		}
		Ok(())
	}
}
