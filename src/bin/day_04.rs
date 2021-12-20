use aoc_input::read_input_lines;

const BOARD_SIZE: usize = 5;

#[derive(Debug)]
struct Board
{
	cases: Vec<i32>,
	picked_cases: Vec<bool>,
}

impl Board {
	fn new(cases: Vec<i32>) -> Self {
		let picked_cases = vec![false; cases.len()];
		Self { cases, picked_cases }
	}

	fn picked(&mut self, number: i32) {
		match self.cases.iter().position(|n| n == &number) {
			Some(index) => self.picked_cases[index] = true,
			None => ()
		}
	}

	fn wins(&self) -> bool {
		// rows
		for row in self.picked_cases.chunks(BOARD_SIZE) {
			if !row.iter().any(|picked| !*picked) {
				return true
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
				return true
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

fn load_boards() -> Result<(Vec<i32>, Vec<Board>), Box<dyn std::error::Error>> {
	let mut lines = read_input_lines()?;
	let numbers = lines.next().expect("can not get the random numbers").unwrap().split(",").filter_map(|number| number.parse::<i32>().ok()).collect::<Vec<_>>();

	let mut boards = Vec::new();
	let mut buffer = Vec::<i32>::with_capacity(BOARD_SIZE * BOARD_SIZE);

	for line in lines {
		let line = line?;
		if line.is_empty() && !buffer.is_empty() {
			boards.push(Board::new(buffer));
			buffer = Vec::<i32>::with_capacity(BOARD_SIZE * BOARD_SIZE);
		} else {
			buffer.extend(line.split_whitespace().filter_map(|number| number.parse::<i32>().ok()));
		}
	}
	boards.push(Board::new(buffer));

	Ok((numbers, boards))
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	let (numbers, mut boards) = load_boards()?;

	for number in numbers {
		for board in boards.iter_mut() {
			board.picked(number);
		}

		for board in &boards {
			if board.wins() {
				println!("{:?}", board);
				println!("Win number: {}\nWin score: {}", number, board.win_score(number));
				return Ok(())
			}
		}
	}

	Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	let (numbers, mut boards) = load_boards()?;

	for number in numbers {
		for board in boards.iter_mut() {
			board.picked(number);
		}

		if boards.len() > 1 {
			boards = boards.into_iter().filter(|board| !board.wins()).collect();
		} else if boards[0].wins() {
			println!("{:?}", boards[0]);
			println!("Win number: {}\nWin score: {}", number, boards[0].win_score(number));
			return Ok(())
		}
	}

	Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
}
