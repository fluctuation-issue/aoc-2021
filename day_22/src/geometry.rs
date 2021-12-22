#[derive(Clone,Eq,PartialEq)]
pub struct Point
{
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

impl Point {
	pub fn zero() -> Self {
		Self { x: 0, y: 0, z: 0 }
	}

	pub fn new(x: i32, y: i32, z: i32) -> Self {
		Self { x, y, z }
	}
}

impl std::fmt::Display for Point {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "({},{},{})", self.x, self.y, self.z)
	}
}

impl std::fmt::Debug for Point {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Point({},{},{})", self.x, self.y, self.z)
	}
}

#[derive(Clone,Eq,PartialEq)]
pub struct Region
{
	pub origin: Point,
	pub width: u64,
	pub height: u64,
	pub depth: u64,
}

impl std::fmt::Display for Region {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{:?} ({}x{}x{})", self.origin, self.width, self.height, self.depth)
	}
}

impl std::fmt::Debug for Region {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "region: origin {:08}, {:08}, {:08} / size {:08}w {:08}h {:08}d", self.origin.x, self.origin.y, self.origin.z, self.width, self.height, self.depth)
	}
}

impl Region {
	pub fn new(origin: Point, width: u64, height: u64, depth: u64) -> Self {
		Self { origin, width, height, depth }
	}

	pub fn from_ranges(x_range: std::ops::Range<i32>, y_range: std::ops::Range<i32>, z_range: std::ops::Range<i32>) -> Self {
		let origin = Point { x: x_range.start, y: y_range.start, z: z_range.start };
		let width = (x_range.end - x_range.start) as u64;
		let height = (y_range.end - y_range.start) as u64;
		let depth = (z_range.end - z_range.start) as u64;
		Self { origin, width, height, depth }
	}

	pub fn size(&self) -> u64 {
		self.width * self.height * self.depth
	}

	pub fn end_x(&self) -> i32 { self.origin.x + self.width as i32 - 1 }
	pub fn end_y(&self) -> i32 { self.origin.y + self.height as i32 - 1 }
	pub fn end_z(&self) -> i32 { self.origin.z + self.depth as i32 - 1 }

	pub fn is_fully_included(&self, within: &Self) -> bool {
		match self.intersection(within) {
			Some(intersection) => intersection == self.clone(),
			None => false
		}
	}

	pub fn intersects(&self, other: &Self) -> bool {
		!(
			self.end_x() < other.origin.x || other.end_x() < self.origin.x ||
			self.end_y() < other.origin.y || other.end_y() < self.origin.y ||
			self.end_z() < other.origin.z || other.end_z() < self.origin.z
		)
	}

	pub fn intersection(&self, other: &Self) -> Option<Self> {
		if self.intersects(other) {
			let x_range = std::cmp::max(self.origin.x, other.origin.x)..(std::cmp::min(self.end_x(), other.end_x())+1);
			let y_range = std::cmp::max(self.origin.y, other.origin.y)..(std::cmp::min(self.end_y(), other.end_y())+1);
			let z_range = std::cmp::max(self.origin.z, other.origin.z)..(std::cmp::min(self.end_z(), other.end_z())+1);

			assert!(x_range.start < x_range.end);
			assert!(y_range.start < y_range.end);
			assert!(z_range.start < z_range.end);
			Some(Self::from_ranges(x_range, y_range, z_range))
		} else {
			None
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{Point,Region};

	#[test]
	fn test_from_ranges() {
		assert_eq!(Region::from_ranges(-49..50, -38..-10, 104..105), Region { origin: Point { x: -49, y: -38, z: 104 }, width: 99, height: 28, depth: 1 });

		let test_region = Region::from_ranges(10..12, 3..5, 7..9);
		assert_eq!(test_region.origin.x, 10);
		assert_eq!(test_region.origin.y, 3);
		assert_eq!(test_region.origin.z, 7);
		assert_eq!(test_region.end_x(), 11);
		assert_eq!(test_region.end_y(), 4);
		assert_eq!(test_region.end_z(), 8);
	}

	#[test]
	fn test_intersections() {
		let test_region = Region::from_ranges(10..12, 3..5, 7..9);
		assert!(test_region.intersects(&Region::from_ranges(11..12, 4..6, 5..8)));
		assert!(!test_region.intersects(&Region::from_ranges(12..13, 0..1, 0..1)));
		assert!(!test_region.intersects(&Region::from_ranges(12..13, 3..5, 7..9)));
		assert_eq!(test_region.intersection(&test_region), Some(test_region.clone()));
		assert_eq!(test_region.intersection(&Region::from_ranges(12..13, 0..1, 0..1)), None);
		assert_eq!(test_region.intersection(&Region::from_ranges(16..20, 3..5, 7..9)), None);
		assert_eq!(test_region.intersection(&Region::from_ranges(11..12, 4..6, 5..8)), Some(Region::from_ranges(11..12, 4..5, 7..8)));
	}

	#[test]
	fn test_inclusion() {
		assert!(Region::from_ranges(14..20, 0..10, 5..10).is_fully_included(&Region::from_ranges(14..20, 0..10, 5..10)));
		assert!(Region::from_ranges(14..20, 0..10, 5..10).is_fully_included(&Region::from_ranges(13..22, -3..10, 5..10)));
		assert!(!Region::from_ranges(14..20, 0..10, 5..10).is_fully_included(&Region::from_ranges(13..22, -3..10, 6..10)));
		assert!(!Region::from_ranges(14..20, 0..10, 5..10).is_fully_included(&Region::from_ranges(13..22, 6..10, 5..10)));
		assert!(!Region::from_ranges(14..20, 0..10, 5..10).is_fully_included(&Region::from_ranges(15..22, -3..10, 5..10)));
	}
}
