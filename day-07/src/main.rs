fn find_least_fuel_position<F: Fn(i32, i32) -> i32>(
	fuel_consumption: F,
	crab_positions: &[i32],
) -> i32 {
	if crab_positions.is_empty() {
		panic!("need at least one crab position");
	}
	let mut crab_positions = crab_positions.to_vec();
	crab_positions.sort_unstable();
	let crab_positions = crab_positions;

	let (mut min, mut min_position) = (i32::MAX, 0);
	for position in crab_positions[0]..*crab_positions.last().unwrap() {
		let fuels = crab_positions
			.iter()
			.map(|n| fuel_consumption(*n, position))
			.collect::<Vec<_>>();
		let fuel = fuels.iter().sum::<i32>();
		if fuel < min {
			min = fuel;
			min_position = position;
		}
	}
	eprintln!("Min position {}", aoc_utils::output::highlight_soft(min_position));
	min
}

fn integers_sum(n: i32) -> i32 {
	(n + 1) * n / 2
}

fn part_1(crab_positions: &[i32]) -> i32 {
	find_least_fuel_position(
		|source, destination| (source - destination).abs(),
		crab_positions,
	)
}

fn part_2(crab_positions: &[i32]) -> i32 {
	find_least_fuel_position(
		|source, destination| integers_sum((source - destination).abs()),
		crab_positions,
	)
}

fn main() -> aoc_utils::Result {
	let crab_positions: Vec<i32> = aoc_utils::input::read_lines()?
		.next()
		.expect("can not read first input line")?
		.split(',')
		.map(|line| line.parse::<i32>())
		.collect::<Result<Vec<_>, _>>()?;
	let min_regular_consumption = part_1(&crab_positions);
	println!(
		"min fuel with regular consumption: {}",
		aoc_utils::output::highlight(min_regular_consumption)
	);

	let min_fuel = part_2(&crab_positions);
	println!("min fuel: {}", aoc_utils::output::highlight(min_fuel));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::integers_sum;

	#[test]
	fn test_integers_sum() {
		assert_eq!(integers_sum(10), 55);
		assert_eq!(integers_sum(11), 66);
	}
}
