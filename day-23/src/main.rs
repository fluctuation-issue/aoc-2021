use path_finding::map_2d::{Map, Point};

use day_23::{
	find_least_enery_required_to_organize_amphipods, Amphipod, AmphipodPosition,
	InitialAmphipodPosition, Tile,
};

fn load_amphipod_positions(map: &Map<Tile>) -> InitialAmphipodPosition {
	let amphipod_positions: Vec<AmphipodPosition> = map
		.iter()
		.filter_map(|(coordinates, tile)| match tile {
			Tile::Amphipod(amphipod) => Some(AmphipodPosition {
				amphipod: *amphipod,
				coordinates,
			}),
			_ => None,
		})
		.collect();
	let min_y = amphipod_positions
		.iter()
		.map(|position| position.coordinates.y)
		.min()
		.unwrap();
	let max_y = amphipod_positions
		.iter()
		.map(|position| position.coordinates.y)
		.max()
		.unwrap();
	let room_depth = max_y - min_y + 1;
	InitialAmphipodPosition {
		amphipod_positions,
		room_depth,
	}
}

fn find_least_enery_required_to_organize_amphipods_untouched_map(map: &Map<Tile>) -> u32 {
	let initial_amphipod_positions = load_amphipod_positions(map);
	find_least_enery_required_to_organize_amphipods(initial_amphipod_positions)
}

fn find_least_enery_required_to_organize_amphipods_altered_map(map: &Map<Tile>) -> u32 {
	let added_amphipods = [
		(Amphipod::Desert, Point::new(3, 3)),
		(Amphipod::Desert, Point::new(3, 4)),
		(Amphipod::Copper, Point::new(5, 3)),
		(Amphipod::Bronze, Point::new(5, 4)),
		(Amphipod::Bronze, Point::new(7, 3)),
		(Amphipod::Amber, Point::new(7, 4)),
		(Amphipod::Amber, Point::new(9, 3)),
		(Amphipod::Copper, Point::new(9, 4)),
	];

	let mut initial_amphipod_positions = load_amphipod_positions(map);
	for position in initial_amphipod_positions.amphipod_positions.iter_mut() {
		if position.coordinates.y > 2 {
			position.coordinates.y = 5;
		}
	}
	initial_amphipod_positions.room_depth = 4;
	for (amphipod, coordinates) in added_amphipods {
		initial_amphipod_positions
			.amphipod_positions
			.push(AmphipodPosition {
				coordinates,
				amphipod,
			});
	}
	initial_amphipod_positions.amphipod_positions.sort();
	find_least_enery_required_to_organize_amphipods(initial_amphipod_positions)
}

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines_to_vec()?.join("\n");
	let map = Map::try_from_string_with_default(&input, Tile::Void)?;
	let minimum_enery_required_to_organize_amphipods =
		find_least_enery_required_to_organize_amphipods_untouched_map(&map);
	println!(
		"minimum enery required to organize amphipods: {}",
		aoc_utils::output::highlight(minimum_enery_required_to_organize_amphipods)
	);

	let minimum_enery_required_to_organize_amphipods =
		find_least_enery_required_to_organize_amphipods_altered_map(&map);
	println!(
		"minimum enery required to organize amphipods after altering map: {}",
		aoc_utils::output::highlight(minimum_enery_required_to_organize_amphipods)
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2};

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			part_1,
			aoc_utils::test::ExampleInputFilePath::Default,
			1,
		)
		.expect("could not parse example for part 1");
	}

	#[test]
	fn test_example_part_2() {
		aoc_utils::test::assert_solution_from_example(
			part_2,
			aoc_utils::test::ExampleInputFilePath::Default,
			2,
		)
		.expect("could not parse example for part 2");
	}
}
