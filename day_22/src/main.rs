use std::str::FromStr;
use std::collections::{HashMap,HashSet};
use std::convert::TryFrom;

const STARTING_CHUNK_SIZE: usize = 4096;
const MIN_SPLIT_CHUNK_SIZE: usize = 2048;
const TEMP_ZERO: u64 = 0;

#[derive(Clone)]
struct RebootSteps
{
	steps: Vec<RebootStep>,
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

#[derive(Clone, Debug)]
struct RebootStep {
	set_on: bool,
	x_range: std::ops::Range<i32>,
	y_range: std::ops::Range<i32>,
	z_range: std::ops::Range<i32>,
}

impl std::fmt::Display for RebootStep {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} ({:?}, {:?}, {:?})", if self.set_on { "on " } else { "off" }, self.x_range, self.y_range, self.z_range)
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

		Ok(Self { set_on, x_range, y_range, z_range })
	}
}

impl RebootStep {
	fn chunk_steps(&self, chunk_size: i32) -> Vec<((i32, i32, i32), RebootStep)> {
		fn min_size(range: &std::ops::Range<i32>, chunk_size: i32) -> i32 {
			(range.start as f32 / chunk_size as f32).floor() as i32
		}

		fn max_size(range: &std::ops::Range<i32>, chunk_size: i32) -> i32 {
			(range.end as f32 / chunk_size as f32).ceil() as i32
		}

		let mut result = Vec::new();
		let (start_chunk_x, start_chunk_y, start_chunk_z)   = (min_size(&self.x_range, chunk_size), min_size(&self.y_range, chunk_size), min_size(&self.z_range, chunk_size));
		let (end_chunk_x, end_chunk_y, end_chunk_z)   = (max_size(&self.x_range, chunk_size), max_size(&self.y_range, chunk_size), max_size(&self.z_range, chunk_size));
		for chunk_z in start_chunk_z..end_chunk_z {
			for chunk_y in start_chunk_y..end_chunk_y {
				for chunk_x in start_chunk_x..end_chunk_x {
					let chunk_coordinates = (chunk_x, chunk_y, chunk_z);
					let start_x = if chunk_x == start_chunk_x   { self.x_range.start }  else { chunk_x * chunk_size };
					let end_x   = if chunk_x == end_chunk_x     { self.x_range.end }    else { (chunk_x+1) * chunk_size };
					let start_y = if chunk_y == start_chunk_y   { self.y_range.start }  else { chunk_y * chunk_size };
					let end_y   = if chunk_y == end_chunk_y     { self.y_range.end }    else { (chunk_y+1) * chunk_size };
					let start_z = if chunk_z == start_chunk_z   { self.z_range.start }  else { chunk_z * chunk_size };
					let end_z   = if chunk_z == end_chunk_z     { self.z_range.end }    else { (chunk_z+1) * chunk_size };
					let new_step = RebootStep {
						set_on: self.set_on,
						x_range: start_x..end_x,
						y_range: start_y..end_y,
						z_range: start_z..end_z,
					};
					result.push((chunk_coordinates, new_step));
				}
			}
		}
		result
	}

	fn size_x(&self) -> u64 { (self.x_range.end - self.x_range.start) as u64 }
	fn size_y(&self) -> u64 { (self.y_range.end - self.y_range.start) as u64 }
	fn size_z(&self) -> u64 { (self.z_range.end - self.z_range.start) as u64 }

	fn size(&self) -> u64 { self.size_x() * self.size_y() * self.size_z() }

	fn intersects(&self, other: &Self) -> bool {
		!(
		self.x_range.end < other.x_range.start + 1 ||
		self.y_range.end < other.y_range.start + 1 ||
		self.z_range.end < other.z_range.start + 1 ||
		other.x_range.end < self.x_range.start + 1 ||
		other.y_range.end < self.y_range.start + 1 ||
		other.z_range.end < self.z_range.start + 1
		)
	}

	fn union_size(&self, other: &Self) -> u64 {
		match self.intersection(other) {
			Some(intersection) => self.size() + other.size() - intersection.size(),
			_ => self.size() + other.size()
		}
	}

	fn intersection(&self, other: &Self) -> Option<Self> {
		if self.intersects(other) {
			let x_range = std::cmp::max(self.x_range.start, other.x_range.start)..std::cmp::min(self.x_range.end, other.x_range.end);
			let y_range = std::cmp::max(self.y_range.start, other.y_range.start)..std::cmp::min(self.y_range.end, other.y_range.end);
			let z_range = std::cmp::max(self.z_range.start, other.z_range.start)..std::cmp::min(self.z_range.end, other.z_range.end);
			assert!(x_range.start < x_range.end);
			assert!(y_range.start < y_range.end);
			assert!(z_range.start < z_range.end);
			Some(Self { set_on: self.set_on, x_range, y_range, z_range })
		} else {
			None
		}
	}
}

fn restrict_ranges(step: &mut RebootStep, min: i32, max: i32) {
	restrict_range(&mut step.x_range, min, max);
	restrict_range(&mut step.y_range, min, max);
	restrict_range(&mut step.z_range, min, max);
}

fn restrict_range<T: Ord + Copy + std::ops::Add<i32, Output=T>>(range: &mut std::ops::Range<T>, min: T, max: T)
{
	range.start = std::cmp::max(min, range.start);
	range.end = std::cmp::min(max + 1, range.end);
}

fn compute_on_cubes_for_steps_with_hashset(steps: &Vec<RebootStep>) -> u32 {
	let mut cubes_on = HashSet::new();
	for step in steps {
		for z in step.z_range.clone() {
			for y in step.y_range.clone() {
				for x in step.x_range.clone() {
					let point = (x, y, z);
					if step.set_on {
						cubes_on.insert(point);
					} else {
						cubes_on.remove(&point);
					}
				}
			}
		}
	}
	cubes_on.len() as u32
}

fn part_1(reboot_steps: &RebootSteps) -> aoc_utils::Result<u32> {
	let mut reboot_steps = reboot_steps.clone();
	for step in reboot_steps.steps.iter_mut() {
		restrict_ranges(step, -50, 50);
	}
	Ok(compute_on_cubes_for_steps_with_hashset(&reboot_steps.steps))
	//Ok(compute_on_cubes_for_steps_by_splitting(&reboot_steps.steps, STARTING_CHUNK_SIZE) as u32)
}

fn compute_on_cubes_for_steps_by_splitting(steps: &[RebootStep], chunk_size: usize) -> u64 {
	let mut splitted_steps = HashMap::<(i32, i32, i32), Vec<RebootStep>>::new();
	for step in steps.iter() {
		for (chunk_coordinates, splitted_step) in step.chunk_steps(chunk_size as i32) {
			match splitted_steps.get_mut(&chunk_coordinates) {
				Some(existing_steps) => (*existing_steps).push(splitted_step),
				None => { splitted_steps.insert(chunk_coordinates, vec![splitted_step]); },
			}
		}
	}
	let mut result = 0;
	for (_, steps) in splitted_steps {
		result += compute_on_cubes_for_steps_for_splitted_chunk(&steps, chunk_size) as u64;
	}
	result
}

fn compute_on_cubes_for_steps_with_intersections(steps: &[RebootStep]) -> u64 {
	TEMP_ZERO
}

fn compute_on_cubes_for_steps_for_splitted_chunk(steps: &Vec<RebootStep>, chunk_size: usize) -> u64 {
	fn incomplete_steps(steps: &[RebootStep], chunk_size: usize) -> u64 {
		match steps.len() {
			1 => if steps[0].set_on { steps[0].size() } else { 0 },
			2 => {
				// different
				if steps[0].set_on != steps[1].set_on {
					let intersection_size = steps[0].intersection(&steps[1]).map(|s| s.size()).unwrap_or(0);
					if steps[0].set_on {
						steps[0].size() - intersection_size
					} else {
						steps[1].size() - intersection_size
					}
				}
				// both set off
				else if !steps[0].set_on {
					0
				}
				// both set on
				else {
					steps[0].union_size(&steps[1])
				}
			},
			_ => if chunk_size < MIN_SPLIT_CHUNK_SIZE + 1 {
				compute_on_cubes_for_steps_with_intersections(steps)
			} else {
				compute_on_cubes_for_steps_by_splitting(steps, chunk_size / 2)
			},
		}
	}

	let last_full_step_index = steps.iter().enumerate().rev().find_map(|(index, step)| if step.x_range.end - step.x_range.start == chunk_size as i32
																 && step.y_range.end - step.y_range.start == chunk_size as i32
																 && step.z_range.end - step.z_range.start == chunk_size as i32
	{
		Some(index)
	} else {
		None
	});
	match last_full_step_index {
		Some(index) => {
			// last step is a full one: overwrite the previous ones
			if index == steps.len() - 1 {
				if steps[index].set_on {
					(chunk_size * chunk_size * chunk_size) as u64
				} else {
					0
				}
			} else {
				incomplete_steps(&steps[..], chunk_size)
			}
		},
		None => incomplete_steps(&steps[..], chunk_size),
	}
}

fn part_2(reboot_steps: &RebootSteps) -> aoc_utils::Result<u64> {
	let result = compute_on_cubes_for_steps_by_splitting(&reboot_steps.steps, STARTING_CHUNK_SIZE);
	Ok(result)
}

fn main() -> aoc_utils::Result {
	let reboot_steps = RebootSteps::try_from(aoc_utils::input::read_lines()?)?;
	let cubes_on = part_1(&reboot_steps)?;
	println!("{} cubes on", cubes_on);
	let cubes_on = part_2(&reboot_steps)?;
	println!("{} cubes on", cubes_on);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{RebootSteps,part_1,part_2};

	#[test]
	fn test_example_1() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_1, aoc_utils::test::ExampleInputFilePath::Version(1), 39).expect("could not parse example");
	}

	#[test]
	fn test_example_2() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_1, aoc_utils::test::ExampleInputFilePath::Version(2), 590784).expect("could not parse example");
	}

	#[test]
	fn test_part_1_example_3() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_1, aoc_utils::test::ExampleInputFilePath::Version(3), 474140).expect("could not parse example");
	}

	#[test]
	fn test_part_2_example_3() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_2, aoc_utils::test::ExampleInputFilePath::Version(3), 2758514936282235).expect("could not parse example");
	}
}
