use aoc_input::read_input_lines;

fn find_least_fuel_position<F: Fn(i32, i32) -> i32>(fuel_consumption: F) -> Result<(), Box<dyn std::error::Error>> {
	let mut crab_positions: Vec<i32> = read_input_lines()?.next().expect("can not read first input line")?.split(",").map(|line| line.parse::<i32>()).collect::<Result<Vec<_>,_>>()?;
	if crab_positions.is_empty() {
		panic!("need at least one crab position");
	}
	crab_positions.sort();
	let crab_positions = crab_positions;

	let (mut min, mut min_position) = (i32::MAX, 0);
	for position in crab_positions[0]..crab_positions[crab_positions.len()-1] {
		let positions = crab_positions.iter().map(|n| fuel_consumption(*n, position)).collect::<Vec<_>>();
		let fuel = positions.iter().sum::<i32>();
		if fuel < min {
			min = fuel;
			min_position = position;
		} else if fuel > min {
			// can break if the fuel is greater because the array as been sorted
			break
		}
	}
	println!("Min fuel {} / position {}", min, min_position);
	Ok(())
}

fn integers_sum(n: i32) -> i32 {
	(n + 1) * n / 2
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	find_least_fuel_position(|source, destination| (source - destination).abs())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	find_least_fuel_position(|source, destination| integers_sum((source - destination).abs()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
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
