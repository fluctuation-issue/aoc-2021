use std::collections::{BinaryHeap, HashSet};
use std::io::Write;

use path_finding::map_2d::{ParseTileError, Point};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub enum Tile {
	Amphipod(Amphipod),
	Wall,
	Void,
	OpenSpace,
}

impl std::convert::TryFrom<char> for Tile {
	type Error = ParseTileError;

	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			' ' => Ok(Self::Void),
			'.' => Ok(Self::OpenSpace),
			'#' => Ok(Self::Wall),
			'A' => Ok(Self::Amphipod(Amphipod::Amber)),
			'B' => Ok(Self::Amphipod(Amphipod::Bronze)),
			'C' => Ok(Self::Amphipod(Amphipod::Copper)),
			'D' => Ok(Self::Amphipod(Amphipod::Desert)),
			_ => Err(Self::Error::UnknownTileCharacter(character)),
		}
	}
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Void => write!(f, " "),
			Self::Wall => write!(f, "#"),
			Self::OpenSpace => write!(f, "."),
			Self::Amphipod(amphipod) => match amphipod {
				Amphipod::Amber => write!(f, "A"),
				Amphipod::Bronze => write!(f, "B"),
				Amphipod::Copper => write!(f, "C"),
				Amphipod::Desert => write!(f, "D"),
			},
		}
	}
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum Amphipod {
	Amber,
	Bronze,
	Copper,
	Desert,
}

impl Amphipod {
	fn energy_per_step(&self) -> u32 {
		match self {
			Self::Amber => 1,
			Self::Bronze => 10,
			Self::Copper => 100,
			Self::Desert => 1000,
		}
	}

	fn destination_room_x(&self) -> usize {
		(*self as u8) as usize * 2 + 3
	}
}

#[derive(Eq, PartialEq, Clone, Hash)]
struct OrganizeAmphipodState {
	cost: u32,
	amphipod_positions: Vec<AmphipodPosition>,
}

impl std::cmp::Ord for OrganizeAmphipodState {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost.cmp(&self.cost)
	}
}

impl std::cmp::PartialOrd for OrganizeAmphipodState {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

const HALLWAY_Y: usize = 1;
const HALLWAY_ABSCISSAS: [usize; 7] = [1, 2, 4, 6, 8, 10, 11];

#[derive(Eq, PartialEq, Copy, Clone, Hash)]
pub struct AmphipodPosition {
	pub amphipod: Amphipod,
	pub coordinates: Point<usize>,
}

impl std::cmp::Ord for AmphipodPosition {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.amphipod
			.cmp(&other.amphipod)
			.then_with(|| self.coordinates.cmp(&other.coordinates))
	}
}

impl std::cmp::PartialOrd for AmphipodPosition {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl AmphipodPosition {
	fn is_in_hallway(&self) -> bool {
		self.coordinates.y < HALLWAY_Y + 1
	}

	fn is_in_room(&self) -> bool {
		!self.is_in_hallway()
	}

	fn is_in_target_room(&self) -> bool {
		self.is_in_room() && self.coordinates.x == self.amphipod.destination_room_x()
	}
}

pub struct InitialAmphipodPosition {
	pub amphipod_positions: Vec<AmphipodPosition>,
	pub room_depth: usize,
}

fn generate_initial_organize_amphipod_state(
	initial_amphipod_positions: InitialAmphipodPosition,
) -> OrganizeAmphipodState {
	OrganizeAmphipodState {
		cost: 0,
		amphipod_positions: initial_amphipod_positions.amphipod_positions,
	}
}

fn are_amphipod_organized(state: &OrganizeAmphipodState) -> bool {
	state
		.amphipod_positions
		.iter()
		.all(|position| position.is_in_target_room())
}

fn is_hallway_free(hallway_occupied: &[bool; 12], source_x: usize, target_x: usize) -> bool {
	if source_x > target_x {
		is_hallway_free_in_range(hallway_occupied, target_x, source_x - 1)
	} else {
		is_hallway_free_in_range(hallway_occupied, source_x + 1, target_x)
	}
}

fn is_hallway_free_in_range(
	hallway_occupied: &[bool; 12],
	inclusive_min_x: usize,
	inclusive_max_x: usize,
) -> bool {
	!HALLWAY_ABSCISSAS
		.iter()
		.filter(|x| (inclusive_min_x..=inclusive_max_x).contains(x))
		.any(|x| hallway_occupied[*x])
}

fn evaluate_cost_for_coordinates_update(
	position: &AmphipodPosition,
	new_coordinates: Point<usize>,
) -> u32 {
	position.amphipod.energy_per_step()
		* get_path_length(position.coordinates, new_coordinates) as u32
}

fn get_distance_to_go_to_hallway_row(start: usize) -> usize {
	if start < HALLWAY_Y {
		HALLWAY_Y - start
	} else {
		start - HALLWAY_Y
	}
}

fn get_distance_to_go_from_hallway_row(end: usize) -> usize {
	if end < HALLWAY_Y {
		HALLWAY_Y - end
	} else {
		end - HALLWAY_Y
	}
}

fn get_path_length(start: Point<usize>, end: Point<usize>) -> usize {
	let x_move = if start.x > end.x {
		start.x - end.x
	} else {
		end.x - start.x
	};
	let y_move =
		get_distance_to_go_to_hallway_row(start.y) + get_distance_to_go_from_hallway_row(end.y);
	x_move + y_move
}

fn generate_new_state_updating_coordinates(
	state: &OrganizeAmphipodState,
	position_index: usize,
	new_coordinates: Point<usize>,
) -> OrganizeAmphipodState {
	let new_cost = state.cost
		+ evaluate_cost_for_coordinates_update(
			&state.amphipod_positions[position_index],
			new_coordinates,
		);
	let mut new_positions = state.amphipod_positions.clone();
	new_positions[position_index].coordinates = new_coordinates;
	new_positions.sort();
	OrganizeAmphipodState {
		cost: new_cost,
		amphipod_positions: new_positions,
	}
}

struct StateOccupation {
	hallway_occupied: [bool; 12],
	rooms_occupation_levels: [usize; 10],
	target_rooms_occupied_by_incorrect_species: [bool; 10],
}

impl StateOccupation {
	fn from_organize_state(state: &OrganizeAmphipodState) -> Self {
		let mut hallway_occupied = [false; 12];
		let mut rooms_occupation_levels = [usize::MAX; 10];
		let mut target_rooms_occupied_by_incorrect_species = [false; 10];
		for position in &state.amphipod_positions {
			if position.is_in_hallway() {
				hallway_occupied[position.coordinates.x] = true;
			} else {
				rooms_occupation_levels[position.coordinates.x] = std::cmp::min(
					rooms_occupation_levels[position.coordinates.x],
					position.coordinates.y,
				);

				if !position.is_in_target_room() {
					target_rooms_occupied_by_incorrect_species[position.coordinates.x] = true;
				}
			}
		}
		Self {
			hallway_occupied,
			rooms_occupation_levels,
			target_rooms_occupied_by_incorrect_species,
		}
	}
}

fn can_go_to_destination_room(
	state_occupation: &StateOccupation,
	position: &AmphipodPosition,
) -> bool {
	let destination_room_x = position.amphipod.destination_room_x();
	!state_occupation.target_rooms_occupied_by_incorrect_species[destination_room_x]
		&& is_hallway_free(
			&state_occupation.hallway_occupied,
			position.coordinates.x,
			destination_room_x,
		)
}

fn can_go_to_hallway(
	state_occupation: &StateOccupation,
	position: &AmphipodPosition,
	destination_hallway_x: usize,
) -> bool {
	!state_occupation.hallway_occupied[destination_hallway_x]
		&& is_hallway_free(
			&state_occupation.hallway_occupied,
			position.coordinates.x,
			destination_hallway_x,
		)
		&& !amphipod_is_blocked_by_another_amphipod_above(
			&state_occupation.rooms_occupation_levels,
			position,
		)
}

fn amphipod_is_blocked_by_another_amphipod_above(
	rooms_occupation_levels: &[usize; 10],
	position: &AmphipodPosition,
) -> bool {
	rooms_occupation_levels[position.coordinates.x] < position.coordinates.y
}

fn generate_new_states(
	current_state: &OrganizeAmphipodState,
	room_depth: usize,
) -> Vec<OrganizeAmphipodState> {
	let mut result = Vec::new();
	let state_occupation = StateOccupation::from_organize_state(current_state);

	for (position_index, position) in current_state.amphipod_positions.iter().enumerate() {
		let destination_room_x = position.amphipod.destination_room_x();
		if position.is_in_target_room()
			&& !state_occupation.target_rooms_occupied_by_incorrect_species[destination_room_x]
		{
			continue;
		}

		let can_go_to_destination_room = can_go_to_destination_room(&state_occupation, position);
		let destination_room_y = std::cmp::min(
			HALLWAY_Y + room_depth,
			state_occupation.rooms_occupation_levels[destination_room_x] - 1,
		);
		let destination_room_point = Point::new(destination_room_x, destination_room_y);

		if position.is_in_hallway() {
			if can_go_to_destination_room {
				result.push(generate_new_state_updating_coordinates(
					current_state,
					position_index,
					destination_room_point,
				));
			}
		} else {
			if can_go_to_destination_room
				&& !amphipod_is_blocked_by_another_amphipod_above(
					&state_occupation.rooms_occupation_levels,
					position,
				)
			{
				result.push(generate_new_state_updating_coordinates(
					current_state,
					position_index,
					destination_room_point,
				));
			}

			for hallway_x in HALLWAY_ABSCISSAS {
				if can_go_to_hallway(&state_occupation, position, hallway_x) {
					result.push(generate_new_state_updating_coordinates(
						current_state,
						position_index,
						Point::new(hallway_x, HALLWAY_Y),
					));
				}
			}
		}
	}
	result
}

fn insert_seen_amphipod_positions(
	seen_positions: &mut HashSet<Vec<AmphipodPosition>>,
	positions: &[AmphipodPosition],
) {
	let mut positions: Vec<AmphipodPosition> = positions.iter().copied().collect();
	positions.sort();
	seen_positions.insert(positions);
}

pub fn find_least_enery_required_to_organize_amphipods(
	initial_amphipod_positions: InitialAmphipodPosition,
) -> u32 {
	let room_depth = initial_amphipod_positions.room_depth;
	let mut heap = BinaryHeap::new();
	heap.push(generate_initial_organize_amphipod_state(
		initial_amphipod_positions,
	));

	let mut seen_positions = HashSet::<Vec<AmphipodPosition>>::new();
	let mut min_cost = u32::MAX;
	while let Some(state) = heap.pop() {
		if seen_positions.contains(&state.amphipod_positions) {
			continue;
		}
		insert_seen_amphipod_positions(&mut seen_positions, &state.amphipod_positions);
		if state.cost >= min_cost {
			continue;
		}
		if are_amphipod_organized(&state) {
			min_cost = std::cmp::min(min_cost, state.cost);
			continue;
		}

		print!(
			"\x1b[1K[\x1b[1Gstates count {} / min cost {}",
			heap.len(),
			min_cost
		);
		std::io::stdout().flush().unwrap();

		for new_state in generate_new_states(&state, room_depth) {
			heap.push(new_state);
		}
	}
	println!();
	min_cost
}
