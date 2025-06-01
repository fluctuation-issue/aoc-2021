const BOARD_SIZE: usize = 5;

#[derive(Debug, Clone)]
struct Board {
	cases: Vec<i32>,
	picked_cases: Vec<bool>,
}

impl Board {
	fn new(cases: Vec<i32>) -> Self {
		let picked_cases = vec![false; cases.len()];
		Self {
			cases,
			picked_cases,
		}
	}

	fn picked(&mut self, number: i32) {
		if let Some(index) = self.cases.iter().position(|n| n == &number) {
			self.picked_cases[index] = true;
		}
	}

	fn wins(&self) -> bool {
		// rows
		for row in self.picked_cases.chunks(BOARD_SIZE) {
			if !row.iter().any(|picked| !*picked) {
				return true;
			}
		}
		// columns
		for column in 0..BOARD_SIZE {
			let mut wins = true;
			for row in 0..BOARD_SIZE {
				if !self.picked_cases[column + row * BOARD_SIZE] {
					wins = false;
					break;
				}
			}
			if wins {
				return true;
			}
		}
		false
	}

	fn win_score(&self, number: i32) -> i32 {
		let mut result = 0;
		for (index, picked) in self.picked_cases.iter().enumerate() {
			if !*picked {
				result += self.cases[index];
			}
		}
		result * number
	}
}

fn load_boards(mut lines: aoc_utils::input::Lines) -> aoc_utils::Result<(Vec<i32>, Vec<Board>)> {
	let numbers = lines
		.next()
		.expect("can not get the random numbers")
		.unwrap()
		.split(',')
		.filter_map(|number| number.parse::<i32>().ok())
		.collect::<Vec<_>>();

	let mut boards = Vec::new();
	let mut buffer = Vec::<i32>::with_capacity(BOARD_SIZE * BOARD_SIZE);

	for line in lines {
		let line = line?;
		if line.is_empty() && !buffer.is_empty() {
			boards.push(Board::new(buffer));
			buffer = Vec::<i32>::with_capacity(BOARD_SIZE * BOARD_SIZE);
		} else {
			buffer.extend(
				line.split_whitespace()
					.filter_map(|number| number.parse::<i32>().ok()),
			);
		}
	}
	boards.push(Board::new(buffer));

	Ok((numbers, boards))
}

fn part_1(numbers: &[i32], mut boards: Vec<Board>) -> i32 {
	for number in numbers {
		for board in boards.iter_mut() {
			board.picked(*number);
		}

		for board in &boards {
			if board.wins() {
				eprintln!("{:?}", board);
				eprintln!("Win number: {}", aoc_utils::output::highlight_soft(number));
				return board.win_score(*number);
			}
		}
	}
	panic!("did not win")
}

fn part_2(numbers: &[i32], mut boards: Vec<Board>) -> i32 {
	for number in numbers {
		for board in boards.iter_mut() {
			board.picked(*number);
		}

		if boards.len() > 1 {
			boards.retain(|board| !board.wins());
		} else if boards[0].wins() {
			eprintln!("{:?}", boards[0]);
			eprintln!("Win number: {}", aoc_utils::output::highlight_soft(number));
			return boards[0].win_score(*number);
		}
	}
	panic!("did not win");
}

fn main() -> aoc_utils::Result {
	let (numbers, boards) = load_boards(aoc_utils::input::read_lines()?)?;
	let win_score = part_1(&numbers, boards.clone());
	println!("Win score: {}", aoc_utils::output::highlight(win_score));
	let win_score = part_2(&numbers, boards);
	println!("Win score: {}", aoc_utils::output::highlight(win_score));
	Ok(())
}
