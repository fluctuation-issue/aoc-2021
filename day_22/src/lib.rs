use std::str::FromStr;
use std::collections::{HashMap,HashSet};

pub mod geometry;
pub use geometry::{Point,Region};

#[derive(Clone)]
pub struct RebootSteps
{
	pub steps: Vec<RebootStep>,
}

impl std::convert::TryFrom<aoc_utils::Lines> for RebootSteps {
	type Error = std::io::Error;
	fn try_from(lines: aoc_utils::Lines) -> std::io::Result<Self> {
		let mut steps = Vec::new();
		for line in lines {
			let line = line?;
			let step = RebootStep::from_str(&line).expect("invalid reboot step");
			steps.push(step);
		}
		Ok(Self { steps })
	}
}

#[derive(Clone)]
pub struct RebootStep {
	set_on: bool,
	pub region: Region,
}

impl std::fmt::Display for RebootStep {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} {}", if self.set_on { "on " } else { "off" }, self.region)
	}
}

impl std::fmt::Debug for RebootStep {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self)
	}
}

impl std::str::FromStr for RebootStep {
	type Err = std::string::ParseError;
	fn from_str(line: &str) -> Result<Self, Self::Err> {
		let words = line.split(" ").collect::<Vec<_>>();
		assert_eq!(words.len(), 2, "Invalid reboot steps. Maybe it contains more than one ' '?");
		let set_on = match words[0] {
			"on" => true,
			"off" => false,
			_ => panic!("invalid reboot on state"),
		};
		let mut ranges = words[1].split(",").filter_map(|range_text| {
			let range_equation_members = range_text.split("=").collect::<Vec<_>>();
			if range_equation_members.len() != 2 {
				None
			} else {
				let range = range_equation_members[1].split("..").map(|range_bound| range_bound.parse::<i32>().expect("range bound must be an integer")).collect::<Vec<_>>();
				if range.len() != 2 {
					None
				}
				else {
					Some((range_equation_members[0], range[0]..range[1]+1))
				}
			}
		}).collect::<HashMap<_, _>>();
		let x_range = ranges.remove("x").expect("need X range");
		let y_range = ranges.remove("y").expect("need Y range");
		let z_range = ranges.remove("z").expect("need Z range");
		let region = Region::from_ranges(x_range, y_range, z_range);

		Ok(Self { set_on, region })
	}
}

impl RebootStep {
	fn intersects(&self, other: &Self) -> bool {
		self.region.intersects(&other.region)
	}
}

fn compute_on_cubes_for_intersecting_steps(steps: &Vec<RebootStep>) -> u64 {
	fn helper(steps: &[RebootStep]) -> u64 {
		let (x_ranges, y_ranges, z_ranges) = steps.iter().fold((Vec::new(), Vec::new(), Vec::new()), |mut acc, current| {
			acc.0.push(InclusiveRange { start: current.region.origin.x, end: current.region.end_x() });
			acc.1.push(InclusiveRange { start: current.region.origin.y, end: current.region.end_y() });
			acc.2.push(InclusiveRange { start: current.region.origin.z, end: current.region.end_z() });
			acc
		});
		let all_x_ranges = find_all_ranges(&x_ranges);
		let all_y_ranges = find_all_ranges(&y_ranges);
		let all_z_ranges = find_all_ranges(&z_ranges);

		let mut result = 0;

		for z_range in all_z_ranges {
			for y_range in &all_y_ranges {
				for x_range in &all_x_ranges {
					let origin = Point { x: x_range.start, y: y_range.start, z: z_range.start };
					let cuboid = Region::new(origin, x_range.length() as u64, y_range.length() as u64, z_range.length() as u64);

					match steps.iter().rev().find(|step| cuboid.is_fully_included(&step.region)) {
						Some(step) => if step.set_on {
							result += cuboid.size();
						},
						None => (),
					}
				}
			}
		}

		result
	}

	// find the last group that includes all the previous ones
	let mut starting_step_index = 0;
	for (index, step) in steps.iter().enumerate().skip(1) {
		if !steps[index-1].region.is_fully_included(&step.region) {
			break
		} else {
			starting_step_index = index;
		}
	}
	helper(&steps[starting_step_index..])
}

#[derive(Hash,Clone,Eq,PartialEq)]
struct InclusiveRange {
	start: i32,
	end: i32,
}

impl std::fmt::Debug for InclusiveRange {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{};{}", self.start, self.end)
	}
}

impl InclusiveRange {
	fn length(&self) -> i32 {
		self.end - self.start + 1
	}

	fn intersects(&self, other: &Self) -> bool {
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

fn find_all_ranges(ranges: &Vec<InclusiveRange>) -> Vec<InclusiveRange>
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

pub fn compute_on_cubes(steps: &Vec<RebootStep>) -> u64
{
	let mut groups = Vec::<Vec<(usize, RebootStep)>>::new();
	for (step_index, step) in steps.iter().enumerate() {
		// find an intersection group
		let mut intersecting_group_indexes = groups.iter()
			.enumerate().filter_map(|(index, intersecting_groups)| if intersecting_groups.iter().any(|group| group.1.intersects(step)) { Some(index) } else { None })
			.collect::<Vec<_>>();
		intersecting_group_indexes.sort();
		match intersecting_group_indexes.len() {
			// no intersections => add a new group
			0 => groups.push(vec![(step_index, step.clone())]),
			// add to the only intersecting group
			1 => groups[intersecting_group_indexes[0]].push((step_index, step.clone())),
			// merge groups
			_ => {
				let merge_target_index = intersecting_group_indexes[0];
				for to_merge_index in intersecting_group_indexes.iter().skip(1).rev() {
					let to_merge_group = groups.remove(*to_merge_index);
					groups[merge_target_index].extend(to_merge_group);
				}
				groups[merge_target_index].push((step_index, step.clone()));
			}

		}
	}
	let mut sum = 0;
	for group in groups.iter_mut() {
		if group.len() == 1 {
			let single_step = &group[0].1;
			if single_step.set_on {
				sum += single_step.region.size();
			}
		} else {
			group.sort_by_key(|group| group.0);
			let steps = group.into_iter().map(|group| group.1.clone()).collect::<Vec<_>>();
			sum += compute_on_cubes_for_intersecting_steps(&steps);
		}
	}
	sum
}
