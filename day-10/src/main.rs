use std::convert::TryInto;

#[derive(Eq, PartialEq, Clone, Debug)]
enum Bracket {
	Parenthesis, // (
	Curly,       // {
	Squared,     // [
	Angled,      // <
}

impl Bracket {
	fn points(&self) -> u64 {
		match self {
			Self::Parenthesis => 3,
			Self::Curly => 1197,
			Self::Squared => 57,
			Self::Angled => 25137,
		}
	}
}

#[derive(Debug)]
struct ChunkItem {
	bracket: Bracket,
	open: bool,
}

#[derive(Debug)]
enum ChunkItemParseError {
	InvalidCharacter,
}

impl std::convert::TryFrom<char> for ChunkItem {
	type Error = ChunkItemParseError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'(' => Ok(Self {
				bracket: Bracket::Parenthesis,
				open: true,
			}),
			')' => Ok(Self {
				bracket: Bracket::Parenthesis,
				open: false,
			}),
			'{' => Ok(Self {
				bracket: Bracket::Curly,
				open: true,
			}),
			'}' => Ok(Self {
				bracket: Bracket::Curly,
				open: false,
			}),
			'[' => Ok(Self {
				bracket: Bracket::Squared,
				open: true,
			}),
			']' => Ok(Self {
				bracket: Bracket::Squared,
				open: false,
			}),
			'<' => Ok(Self {
				bracket: Bracket::Angled,
				open: true,
			}),
			'>' => Ok(Self {
				bracket: Bracket::Angled,
				open: false,
			}),
			_ => Err(Self::Error::InvalidCharacter),
		}
	}
}

impl std::fmt::Display for ChunkItem {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{}",
			match (&self.bracket, self.open) {
				(Bracket::Parenthesis, true) => '(',
				(Bracket::Parenthesis, false) => ')',
				(Bracket::Curly, true) => '{',
				(Bracket::Curly, false) => '}',
				(Bracket::Squared, true) => '[',
				(Bracket::Squared, false) => ']',
				(Bracket::Angled, true) => '<',
				(Bracket::Angled, false) => '>',
			}
		)
	}
}

fn part_1(lines: &[String]) -> u64 {
	let mut score = 0;

	for (line_index, line) in lines.iter().enumerate() {
		let mut stack = std::collections::LinkedList::<ChunkItem>::new();
		for (column_index, character) in line.chars().enumerate() {
			let item: ChunkItem = character.try_into().expect("invalid character");
			eprint!("{}", item);

			if !item.open {
				// the current item is a closing one
				if let Some(last) = stack.pop_back() {
					// last must be an opening
					if !last.open {
						panic!("LAST WAS CLOSE");
					}
					if !last.open || last.bracket != item.bracket {
						score += item.bracket.points();
						let expected = ChunkItem {
							bracket: last.bracket.clone(),
							open: false,
						};
						eprint!(
							"\terror at line {} column {}, found '{}' expected '{}'",
							line_index + 1,
							column_index + 1,
							item,
							expected
						);

						eprintln!();
						for stack_item in stack {
							eprint!("{}", stack_item);
						}
						eprintln!("\n");
						break;
					}
				}
			} else {
				stack.push_back(item);
			}
		}
		eprintln!();
	}
	score
}

fn part_2(lines: &[String]) -> u64 {
	let mut scores = Vec::<u64>::new();
	eprintln!("==================================================================");
	eprintln!("PART 2");

	for (line_index, line) in lines.iter().enumerate() {
		let mut stack = std::collections::LinkedList::<ChunkItem>::new();
		for (column_index, character) in line.chars().enumerate() {
			let item: ChunkItem = character.try_into().expect("invlid character");
			eprint!("{}", item);

			if !item.open {
				// the current item is a closing one
				if let Some(last) = stack.pop_back() {
					// last must be an opening
					if !last.open {
						panic!("LAST WAS CLOSE");
					}
					if !last.open || last.bracket != item.bracket {
						let expected = ChunkItem {
							bracket: last.bracket.clone(),
							open: false,
						};
						eprint!(
							"\terror at line {} column {}, found '{}' expected '{}'",
							line_index + 1,
							column_index + 1,
							item,
							expected
						);

						eprintln!();
						for stack_item in &stack {
							eprint!("{}", stack_item);
						}
						eprintln!();
						stack.clear();
						break;
					}
				}
			} else {
				stack.push_back(item);
			}
		}
		// end of a line
		eprintln!();

		// incomplete line
		if !stack.is_empty() {
			eprint!("\tline {} is imcomplete", line_index + 1);
			eprintln!();
			/*
				): 1 point.
				]: 2 points.
				}: 3 points.
				>: 4 points.
			*/
			let current_score = stack.iter().rev().fold(0, |acc, current| {
				acc * 5
					+ match current.bracket {
						Bracket::Parenthesis => 1,
						Bracket::Squared => 2,
						Bracket::Curly => 3,
						Bracket::Angled => 4,
					}
			});
			scores.push(current_score);
			for stack_item in &stack {
				eprint!("{}", stack_item);
			}
			eprintln!();
		}
	}
	scores.sort_unstable();
	let score = scores[scores.len() / 2];
	eprintln!("{:?}", scores);
	score
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let error_score = part_1(&lines);
	println!("error score: {}", aoc_utils::output::highlight(error_score));

	let middle_score = part_2(&lines);
	println!(
		"middle score: {}",
		aoc_utils::output::highlight(middle_score)
	);
	Ok(())
}
