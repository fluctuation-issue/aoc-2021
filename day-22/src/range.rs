use std::collections::HashSet;

#[derive(Hash, Clone, Copy, Eq, PartialEq)]
pub struct InclusiveRange {
	pub start: i32,
	pub end: i32,
}

impl std::fmt::Debug for InclusiveRange {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{};{}", self.start, self.end)
	}
}

impl InclusiveRange {
	pub fn length(&self) -> i32 {
		self.end - self.start + 1
	}

	pub fn intersects(&self, other: &Self) -> bool {
		self.end + 1 > other.start && self.end < other.end + 1
			|| other.end + 1 > self.start && other.end < self.end + 1
	}
}

impl std::cmp::PartialOrd for InclusiveRange {
	fn partial_cmp(&self, other: &InclusiveRange) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl std::cmp::Ord for InclusiveRange {
	fn cmp(&self, other: &InclusiveRange) -> std::cmp::Ordering {
		let start_cmp = self.start.cmp(&other.start);
		match start_cmp {
			std::cmp::Ordering::Equal => self.end.cmp(&other.end),
			_ => start_cmp,
		}
	}
}

pub fn find_all_ranges(ranges: &[InclusiveRange]) -> Vec<InclusiveRange> {
	fn reduce_intersection_group(group: Vec<InclusiveRange>) -> Vec<InclusiveRange> {
		match group.len() {
			0 => panic!("no ranges"),
			1 => return group,
			_ => (),
		}

		let mut result = Vec::new();
		let mut values = group
			.iter()
			.fold(HashSet::new(), |mut acc, current| {
				acc.insert(current.start);
				acc.insert(current.end);
				acc
			})
			.into_iter()
			.collect::<Vec<_>>();
		values.sort_unstable();
		let mut previous = values[0];
		for value in &values {
			if value - previous > 0 {
				result.push(InclusiveRange {
					start: previous,
					end: value - 1,
				});
			}
			result.push(InclusiveRange {
				start: *value,
				end: *value,
			});
			previous = value + 1;
		}
		result
	}

	if ranges.len() < 2 {
		return ranges.to_vec();
	}

	// make sure ranges are unique and sorted
	let mut ranges = ranges
		.iter()
		.copied()
		.collect::<HashSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();
	ranges.sort();

	// create intersection groups
	let mut intersection_groups = Vec::<Vec<InclusiveRange>>::new();
	while !ranges.is_empty() {
		let range = ranges.remove(0);
		match intersection_groups.iter().position(|group| {
			group
				.iter()
				.any(|other_range| other_range.intersects(&range))
		}) {
			Some(index) => intersection_groups[index].push(range),
			None => intersection_groups.push(vec![range]),
		}
	}
	intersection_groups
		.into_iter()
		.map(reduce_intersection_group)
		.flatten()
		.collect()
}
