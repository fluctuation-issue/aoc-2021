use path_finding::map_2d::{parse_tiles_using_default, ParseTileError};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum SeaCucumberDirection {
	East,
	South,
	Empty,
}

impl std::convert::TryFrom<char> for SeaCucumberDirection {
	type Error = ParseTileError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'>' => Ok(Self::East),
			'v' => Ok(Self::South),
			'.' => Ok(Self::Empty),
			_ => Err(Self::Error::UnknownTileCharacter(character)),
		}
	}
}

fn move_cucumbers(width: usize, height: usize, tiles: &mut [SeaCucumberDirection]) {
	move_east_facing_cucumbers(width, height, tiles);
	move_south_facing_cucumbers(width, height, tiles);
}

fn move_east_facing_cucumbers(width: usize, height: usize, tiles: &mut [SeaCucumberDirection]) {
	for y in 0..height {
		update_east_row(&mut tiles[y * width..(y + 1) * width]);
	}
}

fn get_can_move_east_row(row: &[SeaCucumberDirection]) -> Vec<bool> {
	(0..row.len())
		.map(|x| {
			let next_tile = row[(x + 1) % row.len()];
			matches!(row[x], SeaCucumberDirection::East)
				&& matches!(next_tile, SeaCucumberDirection::Empty)
		})
		.collect()
}

fn update_east_row(row: &mut [SeaCucumberDirection]) {
	for (x, can_move_east) in get_can_move_east_row(row).into_iter().enumerate() {
		if can_move_east {
			row[x] = SeaCucumberDirection::Empty;
			row[(x + 1) % row.len()] = SeaCucumberDirection::East;
		}
	}
}

fn move_south_facing_cucumbers(width: usize, height: usize, tiles: &mut [SeaCucumberDirection]) {
	let mut can_move_south_column = vec![false; height];
	for x in 0..width {
		for y in 0..height {
			can_move_south_column[y] = matches!(tiles[x + y * width], SeaCucumberDirection::South,)
				&& matches!(
					tiles[x + ((y + 1) % height) * width],
					SeaCucumberDirection::Empty
				);
		}

		for y in 0..height {
			if can_move_south_column[y] {
				tiles[x + y * width] = SeaCucumberDirection::Empty;
				tiles[x + ((y + 1) % height) * width] = SeaCucumberDirection::South;
			}
		}
	}
}

fn print_cucumbers(width: usize, height: usize, tiles: &[SeaCucumberDirection]) {
	for y in 0..height {
		for x in 0..width {
			eprint!(
				"{}",
				match tiles[x + y * width] {
					SeaCucumberDirection::East => '>',
					SeaCucumberDirection::South => 'v',
					SeaCucumberDirection::Empty => '.',
				}
			);
		}
		eprintln!();
	}
}

fn main() -> aoc_utils::Result {
	let (width, height, mut tiles) = parse_tiles_using_default(
		aoc_utils::input::read_lines_to_vec()?.iter(),
		SeaCucumberDirection::Empty,
	)?;
	eprintln!("w {} h {}", width, height);
	let mut steps = 0;
	let mut previous_tiles = vec![];

	while previous_tiles != tiles {
		previous_tiles = tiles.clone();
		move_cucumbers(width, height, &mut tiles);
		steps += 1;
	}

	println!(
		"sea cucumbers stop moving after {} steps",
		aoc_utils::output::highlight(steps)
	);
	print_cucumbers(width, height, &tiles);

	Ok(())
}
