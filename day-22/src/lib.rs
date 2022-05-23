use std::collections::HashMap;
use std::str::FromStr;

pub mod geometry;
pub use geometry::{Point, Region};
mod range;

const SPLIT_THRESHOLD: usize = 16;

#[derive(Clone)]
pub struct RebootSteps {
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
		write!(
			f,
			"{} {}",
			if self.set_on { "on " } else { "off" },
			self.region
		)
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
		let words = line.split(' ').collect::<Vec<_>>();
		assert_eq!(
			words.len(),
			2,
			"Invalid reboot steps. Maybe it contains more than one ' '?"
		);
		let set_on = match words[0] {
			"on" => true,
			"off" => false,
			_ => panic!("invalid reboot on state"),
		};
		let mut ranges = words[1]
			.split(',')
			.filter_map(|range_text| {
				let range_equation_members = range_text.split('=').collect::<Vec<_>>();
				if range_equation_members.len() != 2 {
					None
				} else {
					let range = range_equation_members[1]
						.split("..")
						.map(|range_bound| {
							range_bound
								.parse::<i32>()
								.expect("range bound must be an integer")
						})
						.collect::<Vec<_>>();
					if range.len() != 2 {
						None
					} else {
						Some((range_equation_members[0], range[0]..range[1] + 1))
					}
				}
			})
			.collect::<HashMap<_, _>>();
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

fn compute_on_cubes_for_intersecting_steps(steps: &[RebootStep]) -> u64 {
	let steps = filter_steps_to_remove_overwritten(steps);
	split_steps(steps.iter().map(Clone::clone).collect())
}

fn split_steps(steps: Vec<RebootStep>) -> u64 {
	if steps.len() < SPLIT_THRESHOLD {
		compute_on_cubes_with_ranges(&steps[..])
	} else {
		let (min, max) = steps.iter().fold(
			(
				Point::new(i32::MAX, i32::MAX, i32::MAX),
				Point::new(i32::MIN, i32::MIN, i32::MIN),
			),
			|mut acc, current| {
				acc.0.x = std::cmp::min(current.region.origin.x, acc.0.x);
				acc.0.y = std::cmp::min(current.region.origin.y, acc.0.y);
				acc.0.z = std::cmp::min(current.region.origin.z, acc.0.z);
				acc.1.x = std::cmp::max(current.region.end_x(), acc.1.x);
				acc.1.y = std::cmp::max(current.region.end_y(), acc.1.y);
				acc.1.z = std::cmp::max(current.region.end_z(), acc.1.z);
				acc
			},
		);
		let mid_x = (max.x - min.x) / 2 + min.x;
		let mid_y = (max.y - min.y) / 2 + min.y;
		let mid_z = (max.z - min.z) / 2 + min.z;
		let mut splitted = vec![vec![]; 8];
		// create 8 regions by splitting the steps
		let regions = (0..8)
			.map(|region_index| {
				let region_z = region_index / 4;
				let region_y = (region_index / 2) % 2;
				let region_x = region_index % 2;

				let region_start_x = if region_x == 0 { min.x } else { mid_x + 1 };
				let region_end_x = if region_x == 0 { mid_x } else { max.x };
				let region_start_y = if region_y == 0 { min.y } else { mid_y + 1 };
				let region_end_y = if region_y == 0 { mid_y } else { max.y };
				let region_start_z = if region_z == 0 { min.z } else { mid_z + 1 };
				let region_end_z = if region_z == 0 { mid_z } else { max.z };

				let origin = Point::new(region_start_x, region_start_y, region_start_z);
				Region::new(
					origin,
					(region_end_x - region_start_x + 1) as u64,
					(region_end_y - region_start_y + 1) as u64,
					(region_end_z - region_start_z + 1) as u64,
				)
			})
			.collect::<Vec<_>>();
		for (region_index, region) in regions.iter().enumerate() {
			for step in steps.iter() {
				if step.region.is_fully_included(region) {
					splitted[region_index].push(step.clone());
				} else if let Some(split_region) = step.region.intersection(region) {
					let splitted_step = RebootStep {
						set_on: step.set_on,
						region: split_region,
					};
					splitted[region_index].push(splitted_step);
				}
			}
		}
		splitted
			.into_iter()
			.map(|group| compute_on_cubes(&group))
			.sum()
	}
}

fn filter_steps_to_remove_overwritten(steps: &[RebootStep]) -> &[RebootStep] {
	// find the last group that includes all the previous ones
	let mut starting_step_index = 0;
	for (index, step) in steps.iter().enumerate().skip(1) {
		if !steps[index - 1].region.is_fully_included(&step.region) {
			break;
		} else {
			starting_step_index = index;
		}
	}
	&steps[starting_step_index..]
}

fn compute_on_cubes_with_ranges(steps: &[RebootStep]) -> u64 {
	let (x_ranges, y_ranges, z_ranges) =
		steps
			.iter()
			.fold((Vec::new(), Vec::new(), Vec::new()), |mut acc, current| {
				acc.0.push(range::InclusiveRange {
					start: current.region.origin.x,
					end: current.region.end_x(),
				});
				acc.1.push(range::InclusiveRange {
					start: current.region.origin.y,
					end: current.region.end_y(),
				});
				acc.2.push(range::InclusiveRange {
					start: current.region.origin.z,
					end: current.region.end_z(),
				});
				acc
			});
	let all_x_ranges = range::find_all_ranges(&x_ranges);
	let all_y_ranges = range::find_all_ranges(&y_ranges);
	let all_z_ranges = range::find_all_ranges(&z_ranges);

	let mut result = 0;
	for z_range in all_z_ranges {
		for y_range in &all_y_ranges {
			for x_range in &all_x_ranges {
				let origin = Point {
					x: x_range.start,
					y: y_range.start,
					z: z_range.start,
				};
				let cuboid = Region::new(
					origin,
					x_range.length() as u64,
					y_range.length() as u64,
					z_range.length() as u64,
				);

				if let Some(included_step) = steps
					.iter()
					.rev()
					.find(|step| cuboid.is_fully_included(&step.region))
				{
					if included_step.set_on {
						result += cuboid.size();
					}
				}
			}
		}
	}
	result
}

pub fn compute_on_cubes(steps: &[RebootStep]) -> u64 {
	let mut groups = Vec::<Vec<(usize, RebootStep)>>::new();
	for (step_index, step) in steps.iter().enumerate() {
		// find an intersection group
		let mut intersecting_group_indexes = groups
			.iter()
			.enumerate()
			.filter_map(|(index, intersecting_groups)| {
				if intersecting_groups
					.iter()
					.any(|group| group.1.intersects(step))
				{
					Some(index)
				} else {
					None
				}
			})
			.collect::<Vec<_>>();
		intersecting_group_indexes.sort_unstable();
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
			let steps = group
				.iter_mut()
				.map(|group| group.1.clone())
				.collect::<Vec<_>>();
			sum += compute_on_cubes_for_intersecting_steps(&steps);
		}
	}
	sum
}
