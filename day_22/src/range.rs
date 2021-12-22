use std::collections::HashSet;

#[derive(Hash,Clone,Eq,PartialEq)]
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
		self.end + 1 > other.start && self.end < other.end + 1 ||
		other.end + 1 > self.start && other.end < self.end + 1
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
			_ => start_cmp
		}
	}
}

pub fn find_all_ranges(ranges: &Vec<InclusiveRange>) -> Vec<InclusiveRange>
{
	fn reduce_intersection_group(group: Vec<InclusiveRange>) -> Vec<InclusiveRange> {
		let mut result = Vec::new();
		let mut values = group.iter().fold(HashSet::new(), |mut acc, current| {
			acc.insert(current.start);
			acc.insert(current.end);
			acc
		}).into_iter().collect::<Vec<_>>();
		values.sort();
		if values.len() < 2 {
			return vec![]
		}
		result.push(InclusiveRange { start: values[0], end: values[1] - 1});
		let mut previous = values[1];
		for current in &values[1..values.len()-1] {
			if *current - previous > 1 {
				result.push(InclusiveRange { start: previous+1, end: *current-1 });
			}
			result.push(InclusiveRange { start: *current, end: *current });
			previous = *current;
		}
		result.push(InclusiveRange { start: previous+1, end: values[values.len()-1] });

		result
	}

	// make sure ranges are unique and sorted
	let mut ranges = ranges.clone().into_iter().collect::<HashSet<_>>().into_iter().collect::<Vec<_>>();
	ranges.sort();

	// create intersection groups
	let mut intersection_groups = Vec::<Vec<InclusiveRange>>::new();
	while !ranges.is_empty() {
		let range = ranges.remove(0);
		match intersection_groups.iter().position(|group| group.iter().any(|other_range| other_range.intersects(&range))) {
			Some(index) => intersection_groups[index].push(range),
			None => intersection_groups.push(vec![range])
		}
	}
	intersection_groups.into_iter().map(reduce_intersection_group).flatten().collect()
}

