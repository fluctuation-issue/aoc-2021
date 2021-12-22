use std::convert::TryFrom;

use day_22::{Region,Point,RebootSteps,RebootStep,compute_on_cubes};

fn restrict_ranges(steps: &[RebootStep], min: i32, max: i32) -> Vec<RebootStep> {
	let region_size = (max - min + 1) as u64;
	let region = Region::new(Point { x: min, y: min, z: min }, region_size, region_size, region_size);
	steps.iter().filter_map(|step| {
		if !step.region.is_fully_included(&region) {
			None
		} else {
			Some(step.clone())
		}

	}).collect()
}

fn part_1(reboot_steps: &RebootSteps) -> aoc_utils::Result<u64> {
	let steps = restrict_ranges(&reboot_steps.steps, -50, 50);
	Ok(compute_on_cubes(&steps))
}

fn part_2(reboot_steps: &RebootSteps) -> aoc_utils::Result<u64> {
	let result = compute_on_cubes(&reboot_steps.steps);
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
	fn test_part_1_input() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_1, aoc_utils::test::ExampleInputFilePath::Custom(std::path::PathBuf::from("puzzle/input.txt")), 620241).expect("could not parse example");
	}

	#[test]
	fn test_part_2_input() {
		aoc_utils::test::assert_solution_from_example_with_resource::<RebootSteps,_,_>(part_2, aoc_utils::test::ExampleInputFilePath::Custom(std::path::PathBuf::from("puzzle/input.txt")), 1284561759639324).expect("could not parse example");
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
