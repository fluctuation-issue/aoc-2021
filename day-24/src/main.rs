fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	println!(
		"Part 1: {}",
		aoc_utils::output::highlight(day_24::part_1(&lines))
	);
	println!(
		"Part 2: {}",
		aoc_utils::output::highlight(day_24::part_2(&lines))
	);
	Ok(())
}
