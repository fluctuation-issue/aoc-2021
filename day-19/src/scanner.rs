use std::collections::{HashMap, HashSet};
use std::str::FromStr;

pub struct Scanner {
	pub id: i32,
	pub beacons: Vec<Position>,
}

impl std::fmt::Display for Scanner {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		writeln!(f, "Scanner {}", self.id)?;
		for beacon in &self.beacons {
			writeln!(f, "{}", beacon)?;
		}
		Ok(())
	}
}

impl Scanner {
	pub fn load() -> Result<Vec<Scanner>, Box<dyn std::error::Error>> {
		let mut result = Vec::new();
		let mut beacons = Vec::new();
		let mut id = -1;
		let lines = aoc_utils::input::read_lines()?;
		for line in lines {
			let line = line?;
			if line.is_empty() {
				continue;
			} else if line.contains("scanner") {
				if !beacons.is_empty() {
					beacons.sort();
					result.push(Scanner { id, beacons });
					beacons = Vec::new();
				}
				id = line
					.replace("--- scanner ", "")
					.replace(" ---", "")
					.parse::<i32>()
					.expect("id must be an integer");
			} else {
				beacons.push(Position::from_str(&line).expect("invalid beacon"));
			}
		}
		if !beacons.is_empty() {
			beacons.sort();
			result.push(Scanner { id, beacons });
		}
		Ok(result)
	}

	pub fn distances(&self) -> Distances {
		Distances::new(&self.beacons)
	}
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Debug, Clone, Hash)]
pub struct Position {
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

impl Position {
	pub fn abs(&self) -> Self {
		Self {
			x: self.x.abs(),
			y: self.y.abs(),
			z: self.z.abs(),
		}
	}

	pub fn manhattan_distance(&self, to: &Self) -> i32 {
		(self.x - to.x).abs() + (self.y - to.y).abs() + (self.z - to.z).abs()
	}
}

impl std::fmt::Display for Position {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} {} {}", self.x, self.y, self.z)
	}
}

impl std::str::FromStr for Position {
	type Err = std::string::ParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let components = text
			.split(',')
			.filter_map(|component| component.parse::<i32>().ok())
			.collect::<Vec<_>>();
		Ok(Self {
			x: components[0],
			y: components[1],
			z: components[2],
		})
	}
}

impl std::ops::Add for Position {
	type Output = Self;
	fn add(self, other: Position) -> Self::Output {
		Position {
			x: self.x + other.x,
			y: self.y + other.y,
			z: self.z + other.z,
		}
	}
}

impl std::ops::Add<&Position> for Position {
	type Output = Position;
	fn add(self, other: &Position) -> Self::Output {
		Position {
			x: self.x + other.x,
			y: self.y + other.y,
			z: self.z + other.z,
		}
	}
}

impl std::ops::Sub for Position {
	type Output = Self;
	fn sub(self, other: Position) -> Self::Output {
		Position {
			x: self.x - other.x,
			y: self.y - other.y,
			z: self.z - other.z,
		}
	}
}

impl std::ops::Sub for &Position {
	type Output = Position;
	fn sub(self, other: &Position) -> Self::Output {
		Position {
			x: self.x - other.x,
			y: self.y - other.y,
			z: self.z - other.z,
		}
	}
}

/// Rotation matrix for [Position].
pub struct Rotation {
	coefficients: [i32; 9],
}

impl std::fmt::Display for Rotation {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		writeln!(
			f,
			"{} {} {}",
			self.coefficients[0], self.coefficients[1], self.coefficients[2]
		)?;
		writeln!(
			f,
			"{} {} {}",
			self.coefficients[3], self.coefficients[4], self.coefficients[5]
		)?;
		writeln!(
			f,
			"{} {} {}",
			self.coefficients[6], self.coefficients[7], self.coefficients[8]
		)
	}
}

impl Rotation {
	pub fn new(coefficients: [i32; 9]) -> Self {
		Self { coefficients }
	}
}

impl std::ops::Mul<Position> for &Rotation {
	type Output = Position;
	fn mul(self, position: Position) -> Position {
		Position {
			x: self.coefficients[0] * position.x
				+ self.coefficients[1] * position.y
				+ self.coefficients[2] * position.z,
			y: self.coefficients[3] * position.x
				+ self.coefficients[4] * position.y
				+ self.coefficients[5] * position.z,
			z: self.coefficients[6] * position.x
				+ self.coefficients[7] * position.y
				+ self.coefficients[8] * position.z,
		}
	}
}

impl std::ops::Mul<&Position> for &Rotation {
	type Output = Position;
	fn mul(self, position: &Position) -> Position {
		Position {
			x: self.coefficients[0] * position.x
				+ self.coefficients[1] * position.y
				+ self.coefficients[2] * position.z,
			y: self.coefficients[3] * position.x
				+ self.coefficients[4] * position.y
				+ self.coefficients[5] * position.z,
			z: self.coefficients[6] * position.x
				+ self.coefficients[7] * position.y
				+ self.coefficients[8] * position.z,
		}
	}
}

pub struct CoordinatesMap {
	rotation: Rotation,
	translation: Position,
}

impl std::fmt::Display for CoordinatesMap {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		writeln!(f, "Rotation:\n{}", self.rotation)?;
		write!(f, "Translation: {}", self.translation)
	}
}

impl CoordinatesMap {
	pub fn new(rotation: Rotation, translation: Position) -> CoordinatesMap {
		Self {
			rotation,
			translation,
		}
	}

	pub fn map(&self, position: Position) -> Position {
		(&self.rotation * position) + &self.translation
	}

	pub fn map_ref(&self, position: &Position) -> Position {
		(&self.rotation * position) + &self.translation
	}
}

pub struct Distances {
	buffer: Vec<i32>,
	beacons_count: usize,
}

impl Distances {
	fn new(beacons: &[Position]) -> Self {
		let distances_count = integer_sum(beacons.len() - 1);
		let mut result = Vec::with_capacity(distances_count);
		for (i, left_position) in beacons.iter().enumerate() {
			for right_position in &beacons[i + 1..] {
				result.push(
					(left_position.x - right_position.x).pow(2)
						+ (left_position.y - right_position.y).pow(2)
						+ (left_position.z - right_position.z).pow(2),
				);
			}
		}
		Self {
			buffer: result,
			beacons_count: beacons.len(),
		}
	}

	pub fn distances_for_beacon(&self, beacon_index: usize) -> Vec<i32> {
		let mut result = Vec::new();
		let mut skip = 0;
		let mut section_length = self.beacons_count - 1;
		for section_index in 0..beacon_index {
			result.push(self.buffer[skip + beacon_index - section_index - 1]);
			skip += section_length;
			section_length -= 1;
		}
		result.extend(
			self.buffer[skip..skip + self.beacons_count - 1 - result.len()]
				.iter()
				.collect::<Vec<_>>(),
		);
		result
	}

	pub fn all_distances(&self) -> Vec<HashSet<i32>> {
		(0..self.beacons_count)
			.map(|beacon_index| {
				self.distances_for_beacon(beacon_index)
					.into_iter()
					.collect()
			})
			.collect()
	}
}

fn integer_sum(n: usize) -> usize {
	n * (n + 1) / 2
}

pub fn common_beacons(lhs: &Scanner, rhs: &Scanner) -> HashMap<usize, usize> {
	let rhs_distances = rhs.distances();
	let all_rhs_distances = (0..rhs.beacons.len())
		.map(|rhs_beacon_index| {
			rhs_distances
				.distances_for_beacon(rhs_beacon_index)
				.into_iter()
				.collect()
		})
		.collect::<Vec<HashSet<i32>>>();

	let lhs_distances = lhs.distances();
	let mut pairs = HashMap::<usize, usize>::new();

	for lhs_beacon_index in 0..lhs.beacons.len() {
		let lhs_distances: HashSet<i32> = lhs_distances
			.distances_for_beacon(lhs_beacon_index)
			.into_iter()
			.collect();
		let mut best_rhs_beacon_index = 0;
		let mut best_intersection = HashSet::new();
		for (rhs_beacon_index, rhs_distances) in (&all_rhs_distances).iter().enumerate() {
			let current_intersection = lhs_distances
				.intersection(rhs_distances)
				.collect::<HashSet<_>>();
			if current_intersection.len() > best_intersection.len() {
				best_rhs_beacon_index = rhs_beacon_index;
				best_intersection = current_intersection;
			}
		}

		if !best_intersection.is_empty() {
			pairs.insert(lhs_beacon_index, best_rhs_beacon_index);
		}
	}
	pairs
}

pub fn cache_common_beacons(
	all_lhs: &[HashSet<i32>],
	all_rhs: &[HashSet<i32>],
) -> HashSet<(usize, usize)> {
	let mut pairs = HashSet::<(usize, usize)>::new();
	let mut found_rhs_points = HashSet::<usize>::new();

	for (lhs_beacon_index, lhs_distances) in all_lhs.iter().enumerate() {
		let mut best_rhs_beacon_index = 0;
		let mut best_intersection = HashSet::new();
		for (rhs_beacon_index, rhs_distances) in all_rhs.iter().enumerate() {
			let current_intersection = lhs_distances
				.intersection(rhs_distances)
				.collect::<HashSet<_>>();
			if current_intersection.len() > 10 && !found_rhs_points.contains(&rhs_beacon_index) {
				best_rhs_beacon_index = rhs_beacon_index;
				best_intersection = current_intersection;
			}
		}
		if !best_intersection.is_empty() {
			found_rhs_points.insert(best_rhs_beacon_index);
			pairs.insert((lhs_beacon_index, best_rhs_beacon_index));
		}
	}
	pairs
}

struct Columns {
	reference_x: Vec<i32>,
	reference_y: Vec<i32>,
	reference_z: Vec<i32>,
	relative_x: Vec<i32>,
	relative_y: Vec<i32>,
	relative_z: Vec<i32>,
}

impl Columns {
	fn from_diffs(diffs: &[(Position, Position)]) -> Self {
		let mut reference_x = vec![];
		let mut reference_y = vec![];
		let mut reference_z = vec![];
		let mut relative_x = vec![];
		let mut relative_y = vec![];
		let mut relative_z = vec![];
		for diff in diffs {
			reference_x.push(diff.0.x);
			reference_y.push(diff.0.y);
			reference_z.push(diff.0.z);
			relative_x.push(diff.1.x);
			relative_y.push(diff.1.y);
			relative_z.push(diff.1.z);
		}
		Self {
			reference_x,
			reference_y,
			reference_z,
			relative_x,
			relative_y,
			relative_z,
		}
	}

	fn to_coordinates_map(
		&self,
		first_reference: &Position,
		first_relative: &Position,
	) -> CoordinatesMap {
		let make_column_absolute =
			|column: &Vec<i32>| column.iter().map(|n| (*n).abs()).collect::<Vec<_>>();
		let signed_relatives = vec![&self.relative_x, &self.relative_y, &self.relative_z];
		let relatives = vec![
			make_column_absolute(&self.relative_x),
			make_column_absolute(&self.relative_y),
			make_column_absolute(&self.relative_z),
		];
		let indexes = vec![&self.reference_x, &self.reference_y, &self.reference_z]
			.iter()
			.filter_map(|column| {
				let column = make_column_absolute(column);
				relatives.iter().position(|c| c == &column)
			})
			.collect::<Vec<_>>();
		assert_eq!(indexes.len(), 3, "length must be 3");
		assert_ne!(indexes[0], indexes[1]);
		assert_ne!(indexes[1], indexes[2]);
		assert_ne!(indexes[0], indexes[2]);
		let toggle_x = &self.reference_x != signed_relatives[indexes[0]];
		let toggle_y = &self.reference_y != signed_relatives[indexes[1]];
		let toggle_z = &self.reference_z != signed_relatives[indexes[2]];
		let mut coefficients = [0; 9];
		coefficients[indexes[0]] = if toggle_x { -1 } else { 1 };
		coefficients[3 + indexes[1]] = if toggle_y { -1 } else { 1 };
		coefficients[6 + indexes[2]] = if toggle_z { -1 } else { 1 };
		let rotation = Rotation::new(coefficients);
		let translation = first_reference - &(&rotation * first_relative);
		CoordinatesMap::new(rotation, translation)
	}
}

fn find_matching_position_diffs(
	matching_positions: Vec<(&Position, &Position)>,
) -> Vec<(Position, Position)> {
	let mut diffs = Vec::new();
	let mut previous = Option::<(&Position, &Position)>::None;
	for (lhs, rhs) in matching_positions {
		if let Some(previous) = previous {
			diffs.push((lhs - previous.0, rhs - previous.1));
		}
		previous = Some((lhs, rhs));
	}
	diffs
}

pub fn find_coordinates_map(
	scanner: &Scanner,
	other: &Scanner,
	common_beacons: &[(usize, usize)],
) -> CoordinatesMap {
	let matching_points = common_beacons
		.iter()
		.map(|(key, value)| (&scanner.beacons[*key], &other.beacons[*value]))
		.collect::<Vec<_>>();
	let (first_reference, first_relative) = (matching_points[0].0, matching_points[0].1);
	let diffs = find_matching_position_diffs(matching_points);
	let columns = Columns::from_diffs(&diffs);
	columns.to_coordinates_map(first_reference, first_relative)
}

#[cfg(test)]
mod tests {
	use super::{Position, Rotation, Scanner};

	#[test]
	fn test_distances() {
		let beacons = vec![
			Position {
				x: 404,
				y: -588,
				z: -901,
			},
			Position {
				x: 528,
				y: -643,
				z: 409,
			},
			Position {
				x: -838,
				y: 591,
				z: 734,
			},
			Position {
				x: 390,
				y: -675,
				z: -793,
			},
			Position {
				x: -537,
				y: -823,
				z: -458,
			},
			Position {
				x: -485,
				y: -357,
				z: 347,
			},
			Position {
				x: -345,
				y: -311,
				z: 381,
			},
			Position {
				x: -661,
				y: -816,
				z: -575,
			},
			Position {
				x: -876,
				y: 649,
				z: 763,
			},
			Position {
				x: -618,
				y: -824,
				z: -621,
			},
			Position {
				x: 553,
				y: 345,
				z: -567,
			},
			Position {
				x: 474,
				y: 580,
				z: 667,
			},
			Position {
				x: -447,
				y: -329,
				z: 318,
			},
			Position {
				x: -584,
				y: 868,
				z: -557,
			},
			Position {
				x: 544,
				y: -627,
				z: -890,
			},
			Position {
				x: 564,
				y: 392,
				z: -477,
			},
			Position {
				x: 455,
				y: 729,
				z: 728,
			},
			Position {
				x: -892,
				y: 524,
				z: 684,
			},
			Position {
				x: -689,
				y: 845,
				z: -530,
			},
			Position {
				x: 423,
				y: -701,
				z: 434,
			},
			Position {
				x: 7,
				y: -33,
				z: -71,
			},
			Position {
				x: 630,
				y: 319,
				z: -379,
			},
			Position {
				x: 443,
				y: 580,
				z: 662,
			},
			Position {
				x: -789,
				y: 900,
				z: -551,
			},
			Position {
				x: 459,
				y: -707,
				z: 401,
			},
		];
		let scanner = Scanner { id: -1, beacons };
		let all_distances = scanner.distances();
		for beacon_index in 0..scanner.beacons.len() {
			let left_position = &scanner.beacons[beacon_index];
			let mut result = Vec::new();
			for other_beacon_index in 0..scanner.beacons.len() {
				if other_beacon_index == beacon_index {
					continue;
				}
				let right_position = &scanner.beacons[other_beacon_index];
				result.push(
					(left_position.x - right_position.x).pow(2)
						+ (left_position.y - right_position.y).pow(2)
						+ (left_position.z - right_position.z).pow(2),
				);
			}
			assert_eq!(
				result.len(),
				scanner.beacons.len() - 1,
				"beacons distances length"
			);
			assert_eq!(
				result.len(),
				all_distances.distances_for_beacon(beacon_index).len(),
				"invalid length distances for beacon with index {}",
				beacon_index
			);
			assert_eq!(
				result,
				all_distances.distances_for_beacon(beacon_index),
				"invalid distances for beacon with index {}",
				beacon_index
			);
		}
	}

	#[test]
	fn test_identity_rotation_matrix() {
		let expected = Position { x: 1, y: 3, z: 6 };
		let position = Position { x: 1, y: 3, z: 6 };
		let identity_rotation = Rotation {
			coefficients: [1, 0, 0, 0, 1, 0, 0, 0, 1],
		};
		assert_eq!(expected, &identity_rotation * position);
	}

	#[test]
	fn test_swap_x_and_y_rotation_matrix() {
		let expected = Position { x: 3, y: 1, z: 6 };
		let position = Position { x: 1, y: 3, z: 6 };
		let identity_rotation = Rotation {
			coefficients: [0, 1, 0, 1, 0, 0, 0, 0, 1],
		};
		assert_eq!(expected, &identity_rotation * position);

		let expected = Position { x: -3, y: 1, z: 6 };
		let position = Position { x: 1, y: 3, z: 6 };
		let identity_rotation = Rotation {
			coefficients: [0, -1, 0, 1, 0, 0, 0, 0, 1],
		};
		assert_eq!(expected, &identity_rotation * position);
	}
}
