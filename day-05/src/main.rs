use day_05::{Lines, part_1, part_2};

fn main() -> aoc_utils::Result {
	let lines = Lines::try_from(aoc_utils::input::read_lines()?)?;
	let overlaps_vertical_and_horizontal = part_1(&lines);
	let overlaps = part_2(&lines);

	println!(
		"Overlaps: {}",
		aoc_utils::output::highlight(overlaps_vertical_and_horizontal)
	);
	println!("Overlaps: {}", aoc_utils::output::highlight(overlaps));
	Ok(())
}
