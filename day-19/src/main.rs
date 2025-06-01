use std::collections::{HashMap, HashSet};

use day_19::scanner::{self, CoordinatesMap, Position, Scanner};

type Transformations = HashMap<(i32, i32), CoordinatesMap>;
type TransformationsToApply = Vec<Vec<(i32, i32)>>;

fn transformation_list(keys: &[&(i32, i32)], from: i32) -> Option<Vec<(i32, i32)>> {
	fn helper(
		keys: &[&(i32, i32)],
		from: i32,
		mut done_from: HashSet<i32>,
	) -> Option<Vec<(i32, i32)>> {
		done_from.insert(from);
		if from == 0 {
			Some(vec![])
		} else {
			let list = keys.iter().filter_map(|(key_from, to)| {
				if *key_from != from || done_from.contains(to) {
					None
				} else if let Some(path_after) = helper(keys, *to, done_from.clone()) {
					let mut result = vec![(*key_from, *to)];
					result.extend(path_after);
					Some(result)
				} else {
					None
				}
			});
			list.fold(None, |acc, current| match acc {
				None => Some(current),
				Some(previous) => {
					if current.len() < previous.len() {
						Some(current)
					} else {
						Some(previous)
					}
				}
			})
		}
	}
	helper(keys, from, HashSet::new())
}

fn make_positions_relative(
	transformations: &Transformations,
	positions: &mut [Position],
	transformations_to_apply: &[(i32, i32)],
) {
	for transformation_to_apply in transformations_to_apply {
		let transformation = transformations
			.get(transformation_to_apply)
			.expect("no such transformations");
		for position in positions.iter_mut() {
			*position = transformation.map_ref(position);
		}
	}
}

fn get_all_transformations(scanners: &[Scanner]) -> (Transformations, TransformationsToApply) {
	let mut transformations = Transformations::new();

	let all_distances = scanners.iter().map(|scanner| scanner.distances());
	let cache = all_distances
		.map(|distances| distances.all_distances())
		.collect::<Vec<_>>();
	for outer_scanner_index in 0..scanners.len() {
		let outer_scanner = &scanners[outer_scanner_index];
		for inner_scanner_index in (outer_scanner_index + 1)..scanners.len() {
			let inner_scanner = &scanners[inner_scanner_index];
			let common_beacons = scanner::cache_common_beacons(
				&cache[outer_scanner_index],
				&cache[inner_scanner_index],
			);
			if common_beacons.len() < 12 {
				continue;
			} else {
				let map = scanner::find_coordinates_map(
					outer_scanner,
					inner_scanner,
					&common_beacons
						.iter()
						.map(|(key, value)| (*key, *value))
						.collect::<Vec<_>>(),
				);
				transformations.insert((inner_scanner.id, outer_scanner.id), map);
				if outer_scanner.id != 0 {
					let map = scanner::find_coordinates_map(
						inner_scanner,
						outer_scanner,
						&common_beacons
							.iter()
							.map(|(key, value)| (*value, *key))
							.collect::<Vec<_>>(),
					);
					transformations.insert((outer_scanner.id, inner_scanner.id), map);
				}
			}
		}
	}

	let keys = transformations.keys().collect::<Vec<_>>();
	let all_transformations = scanners
		.iter()
		.map(|scanner| {
			transformation_list(&keys, scanner.id).expect("can not make a transformation list")
		})
		.collect::<Vec<_>>();
	(transformations, all_transformations)
}

fn part_1(
	scanners: &[Scanner],
	transformations: &Transformations,
	all_transformations_to_apply: &TransformationsToApply,
) {
	let mut beacons = HashSet::<Position>::new();
	for (scanner, transformations_to_apply) in scanners.iter().zip(all_transformations_to_apply) {
		let mut new_beacons = scanner.beacons.clone();
		make_positions_relative(transformations, &mut new_beacons, transformations_to_apply);
		beacons.extend(new_beacons.into_iter());
	}
	println!(
		"Number of beacons: {}",
		aoc_utils::output::highlight(beacons.len())
	);
}

fn part_2(
	scanners: &[Scanner],
	transformations: &Transformations,
	all_transformations_to_apply: &TransformationsToApply,
) {
	let scanner_positions = all_transformations_to_apply
		.iter()
		.map(|transformations_to_apply| {
			let mut buffer = vec![Position { x: 0, y: 0, z: 0 }];
			make_positions_relative(transformations, &mut buffer, transformations_to_apply);
			buffer[0].clone()
		})
		.collect::<Vec<_>>();

	let scanners_with_position = scanner_positions.iter().zip(scanners).collect::<Vec<_>>();
	for (position, scanner) in &scanners_with_position {
		eprintln!(
			"Scanner with id {} has position: {}",
			scanner.id,
			aoc_utils::output::highlight_soft(position)
		);
	}

	let mut max_distance = 0;
	let (mut lhs_index, mut rhs_index) = (0, 0);
	for (i, lhs_scanner_with_position) in scanners_with_position.iter().enumerate() {
		for (j, rhs_scanner_with_position) in scanners_with_position.iter().enumerate().skip(i + 1)
		{
			let current_distance = lhs_scanner_with_position
				.0
				.manhattan_distance(rhs_scanner_with_position.0);
			if current_distance > max_distance {
				max_distance = current_distance;
				lhs_index = i;
				rhs_index = j;
			}
		}
	}
	eprintln!(
		"Max distance from scanner with id {}: {}",
		scanners_with_position[lhs_index].1.id,
		aoc_utils::output::highlight_soft(scanners_with_position[lhs_index].0)
	);
	eprintln!(
		"Max distance to scanner with id {}: {}",
		scanners_with_position[rhs_index].1.id,
		aoc_utils::output::highlight(scanners_with_position[rhs_index].0)
	);
	println!(
		"Manhattan distance: {}",
		aoc_utils::output::highlight(max_distance)
	);
}

fn main() -> aoc_utils::Result {
	let scanners = Scanner::load()?;
	let (transformations, all_transformations_to_apply) = get_all_transformations(&scanners);
	part_1(&scanners, &transformations, &all_transformations_to_apply);
	part_2(&scanners, &transformations, &all_transformations_to_apply);
	Ok(())
}
