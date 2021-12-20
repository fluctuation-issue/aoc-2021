use aoc_utils;

#[derive(Clone)]
struct Grid {
	width: usize,
	height: usize,
	cases: Vec<u8>,
}

impl std::fmt::Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			writeln!(f, "{}", self.cases[y*self.width..(y+1)*self.width].iter().filter_map(|digit| char::from_digit(*digit as u32, 10)).collect::<String>())?;
		}
		Ok(())
	}
}

impl Grid {
	fn load() -> Result<Self, Box<dyn std::error::Error>> {
		let mut lines = aoc_utils::input::read_lines()?;
		let first_line = lines.next().expect("can not get the firt line")?;
		let width = first_line.len();
		let mut cases: Vec<u8> = first_line.chars().filter_map(|character| Some(character.to_digit(10)? as u8)).collect();
		let mut height = 1;

		for line in lines {
			let line = line?;
			height += 1;
			cases.extend(line.chars().filter_map(|character| Some(character.to_digit(10)? as u8)));
		}

		Ok(Self { width, height, cases })
	}

	fn risk_level(&self, x: usize, y: usize) -> u8 {
		self.cases[x + y * self.width]
	}
}

#[derive(Debug)]
enum Direction {
	Right,
	Bottom,
	Both,
}

#[derive(Debug)]
struct Lowest {
	direction: Direction,
	sum: u32
}

fn find_lowest_directions(grid: &Grid) -> Vec<Lowest> {
	let mut lowest_directions = Vec::new();
	for _ in 0..grid.cases.len() {
		lowest_directions.push(Lowest { direction: Direction::Right, sum: 0 });
	}
	let last = lowest_directions.len() - 1;
	lowest_directions[last].sum = grid.risk_level(grid.width - 1, grid.height - 1) as u32;

	let generations = 2 * std::cmp::max(grid.width, grid.height);
	for generation in 2..generations {
		let positions = (0..generation).zip((0..generation).rev()).filter_map(|(x, y)| if x + 1 > grid.width || y + 1 > grid.height { None } else { Some((grid.width - x - 1, grid.height - y - 1)) }).collect::<Vec<_>>();
		for (x, y) in positions {
			let direction;
			let sum;
			if x + 1 == grid.width {
				direction = Direction::Bottom;
				sum = lowest_directions[x + (y + 1) * grid.width].sum;
			} else if y + 1 == grid.height {
				direction = Direction::Right;
				sum = lowest_directions[x + 1 + y * grid.width].sum;
			} else {
				let sum_right = lowest_directions[x + 1 + y * grid.width].sum;
				let sum_bottom = lowest_directions[x + (y + 1) * grid.width].sum;
				match sum_right.cmp(&sum_bottom) {
					std::cmp::Ordering::Equal => {
						direction = Direction::Both;
						sum = sum_right;
					}
					std::cmp::Ordering::Greater => {
						direction = Direction::Bottom;
						sum = sum_bottom;
					},
					std::cmp::Ordering::Less => {
						direction = Direction::Right;
						sum = sum_right;
					},
				}
			}
			lowest_directions[x + y * grid.width].sum = sum + grid.risk_level(x, y) as u32;
			lowest_directions[x + y * grid.width].direction = direction;
		}
	}
	lowest_directions
}

fn bottom_left_lowest_path(width: usize, height: usize, lowest_directions: &Vec<Lowest>) -> Vec<(usize, usize)> {
	let mut x = 0;
	let mut y = 0;
	let mut path = Vec::new();
	while x < width && y < height {
		path.push((x, y));
		match lowest_directions[x + y * width].direction {
			Direction::Right => x += 1,
			_ => y += 1,
		}
	}
	path
}

fn print_path(grid: &Grid, path: &Vec<(usize, usize)>) {
	for y in 0..grid.height {
		for x in 0..grid.width {
			if path.contains(&(x, y)) {
				print!("\x1b[31m{}\x1b[0m", grid.risk_level(x, y));
			} else {
				print!("{}", grid.risk_level(x, y));
			}
		}
		println!("");
	}
}

fn part_1(grid: Grid) {
	println!("======\nPART 1");
	let lowest_directions = find_lowest_directions(&grid);
	let path = bottom_left_lowest_path(grid.width, grid.height, &lowest_directions);
	print_path(&grid, &path);
	println!("Result: {}", lowest_directions[0].sum - grid.risk_level(0, 0) as u32);
}

fn scaled(mut grid: Grid, factor: usize) -> Grid {
	// scale the grid
	let cases = grid.cases.clone();
	let origin_width = grid.width;
	let origin_height = grid.height;
	grid.width *= factor;
	grid.height *= factor;
	grid.cases.resize(grid.cases.len() * factor * factor, 0);
	for tile_y in 0..factor {
		for tile_x in 0..factor {
			let risk_level_increment = (tile_y + tile_x) as u8;
			for y in 0..origin_height {
				let new_y = tile_y * origin_height + y;
				for x in 0..origin_width {
					let new_x = tile_x * origin_width + x;
					grid.cases[new_x + new_y * grid.width] = (cases[x + y * origin_width] + risk_level_increment - 1) % 9 + 1;
				}
			}
		}
	}
	grid
}

#[derive(Hash,Eq,PartialEq,Clone,Debug)]
struct Point(usize, usize);

fn find_lowest_path(grid: &Grid) -> Result<Vec<Point>, ()> {
	/*
	function reconstruct_path(cameFrom, current)
	total_path := {current}
	while current in cameFrom.Keys:
		current := cameFrom[current]
		total_path.prepend(current)
	return total_path

	// A* finds a path from start to goal.
	// h is the heuristic function. h(n) estimates the cost to reach goal from node n.
	function A_Star(start, goal, h)
		// The set of discovered nodes that may need to be (re-)expanded.
		// Initially, only the start node is known.
		// This is usually implemented as a min-heap or priority queue rather than a hash-set.
		openSet := {start}

		// For node n, cameFrom[n] is the node immediately preceding it on the cheapest path from start
		// to n currently known.
		cameFrom := an empty map

		// For node n, gScore[n] is the cost of the cheapest path from start to n currently known.
		gScore := map with default value of Infinity
		gScore[start] := 0

		// For node n, fScore[n] := gScore[n] + h(n). fScore[n] represents our current best guess as to
		// how short a path from start to finish can be if it goes through n.
		fScore := map with default value of Infinity
		fScore[start] := h(start)

		while openSet is not empty
			// This operation can occur in O(1) time if openSet is a min-heap or a priority queue
			current := the node in openSet having the lowest fScore[] value
			if current = goal
				return reconstruct_path(cameFrom, current)

			openSet.Remove(current)
			for each neighbor of current
				// d(current,neighbor) is the weight of the edge from current to neighbor
				// tentative_gScore is the distance from start to the neighbor through current
				tentative_gScore := gScore[current] + d(current, neighbor)
				if tentative_gScore < gScore[neighbor]
					// This path to neighbor is better than any previous one. Record it!
					cameFrom[neighbor] := current
					gScore[neighbor] := tentative_gScore
					fScore[neighbor] := tentative_gScore + h(neighbor)
					if neighbor not in openSet
						openSet.add(neighbor)

		// Open set is empty but goal was never reached
		return failure
	*/
	fn neighbour_offset_x(index: i32) -> i32 {
		((index + 1) % 3) - 1
	}

	fn neighbour_offset_y(index: i32) -> i32 {
		neighbour_offset_x((index + 2) % 4)
	}

	fn reconstruct_path(came_from: &std::collections::HashMap<Point, Point>, mut current: Point) -> Vec<Point> {
		let mut result = Vec::new();
		result.push(current.clone());
		while came_from.contains_key(&current) {
			current = came_from.get(&current).unwrap().clone();
			result.insert(0, current.clone());
		}
		result
	}

	fn h_score(point: &Point) -> u32 {
		(point.0 + point.1) as u32
	}

	fn neighbours(point: &Point, grid: &Grid) -> Vec<Point> {
		(0..4).filter_map(|i| {
			let offset_x = neighbour_offset_x(i);
			let offset_y = neighbour_offset_y(i);
			if (point.0 < 1 && offset_x < 0) || (point.1 < 1 && offset_y < 0) {
				None
			} else {
				let x = (point.0 as i32 + offset_x) as usize;
				let y = (point.1 as i32 + offset_y) as usize;
				if x + 1 > grid.width || y + 1 > grid.height {
					None
				} else {
					Some(Point(x, y))
				}
			}
		}).collect()
	}

	let start = Point(0, 0);
	let goal = Point(grid.width-1, grid.height-1);
	let mut came_from = std::collections::HashMap::<Point, Point>::new();
	let mut open_set = std::collections::HashSet::<Point>::new();
	open_set.insert(start.clone());
	let mut g_score = std::collections::HashMap::<Point, u32>::new();
	g_score.insert(start.clone(), 0);
	let mut f_score = std::collections::HashMap::<Point, u32>::new();
	f_score.insert(start.clone(), h_score(&start));
	while !open_set.is_empty() {
		let current = if open_set.len() == 1 {
			open_set.iter().next().unwrap().clone()
		} else {
			let mut iter = open_set.iter();
			let first = iter.next().unwrap();
			let first_f = *f_score.get(&first).unwrap_or(&u32::MAX);
			iter.fold((first, first_f), |acc, current| {
				let new_f = *f_score.get(&current).unwrap_or(&u32::MAX);
				if new_f < acc.1 {
					(current, new_f)
				} else {
					acc
				}
			}).0.clone()
		};
		if current == goal {
			return Ok(reconstruct_path(&came_from, current))
		}
		open_set.remove(&current);
		println!("{}", open_set.len());
		for neighbour in neighbours(&current, grid) {
			let g_score_attempt = match g_score.get(&current) {
				Some(score) => score + grid.cases[neighbour.0 + neighbour.1 * grid.width] as u32,
				None => continue,
			};
			let neighbour_g_score = *g_score.get(&neighbour).unwrap_or(&u32::MAX);
			// This path to neighbor is better than any previous one. Record it!
			if g_score_attempt < neighbour_g_score {
				came_from.insert(neighbour.clone(), current.clone());
				g_score.insert(neighbour.clone(), g_score_attempt);
				f_score.insert(neighbour.clone(), g_score_attempt + h_score(&neighbour));
				if !open_set.contains(&neighbour) {
					open_set.insert(neighbour);
				}
			}
		}
	}

	Err(())

}

fn part_2(grid: Grid) {
	println!("======\nPART 2");
	let grid = scaled(grid, 5);
	let path = find_lowest_path(&grid).expect("can not find path").into_iter().map(|point| (point.0, point.1)).collect::<Vec<_>>();
	let sum = path.iter().skip(1).fold(0, |acc, point| acc + grid.risk_level(point.0, point.1) as u32);
	println!("Total risk level: {}", sum);
}

fn main() -> aoc_utils::Result {
	let grid = Grid::load()?;
	println!("{}", grid);
	part_1(grid.clone());
	part_2(grid);
	Ok(())
}

