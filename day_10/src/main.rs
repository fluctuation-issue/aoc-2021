use std::convert::TryInto;

use aoc_input::read_input_lines;

#[derive(Eq, PartialEq, Clone, Debug)]
enum Bracket {
	Parenthesis,    // (
	Curly,          // {
	Squared,        // [
	Angled,         // <
}

impl Bracket {
	fn points(&self) -> u64 {
		match self {
			Self::Parenthesis   => 3,
			Self::Curly         => 1197,
			Self::Squared       => 57,
			Self::Angled        => 25137,
		}
	}
}

#[derive(Debug)]
struct ChunkItem {
	bracket: Bracket,
	open: bool,
}

#[derive(Debug)]
enum ChunkItemParseError
{
	InvalidCharacter,
}

impl std::convert::TryFrom<char> for ChunkItem {
	type Error = ChunkItemParseError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'(' => Ok(Self { bracket: Bracket::Parenthesis, open: true }),
			')' => Ok(Self { bracket: Bracket::Parenthesis, open: false }),
			'{' => Ok(Self { bracket: Bracket::Curly, open: true }),
			'}' => Ok(Self { bracket: Bracket::Curly, open: false }),
			'[' => Ok(Self { bracket: Bracket::Squared, open: true }),
			']' => Ok(Self { bracket: Bracket::Squared, open: false }),
			'<' => Ok(Self { bracket: Bracket::Angled, open: true }),
			'>' => Ok(Self { bracket: Bracket::Angled, open: false }),
			_ => Err(Self::Error::InvalidCharacter),
		}
	}
}

impl std::fmt::Display for ChunkItem {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", match (&self.bracket, self.open) {
			(Bracket::Parenthesis, true)   => '(',
			(Bracket::Parenthesis, false)  => ')',
			(Bracket::Curly, true)         => '{',
			(Bracket::Curly, false)        => '}',
			(Bracket::Squared, true)       => '[',
			(Bracket::Squared, false)      => ']',
			(Bracket::Angled, true)        => '<',
			(Bracket::Angled, false)       => '>',
		})
	}
}

fn part_1() -> aoc_input::Result {
	let lines = read_input_lines()?;
	let mut score = 0;

	for (line_index, line) in lines.filter_map(|line| line.ok()).enumerate() {
		let mut stack = std::collections::LinkedList::<ChunkItem>::new();
		for (column_index, character) in line.chars().enumerate() {
			let item: ChunkItem = character.try_into().expect("invlid character");
			print!("{}", item);

			if !item.open { // the current item is a closing one
				match stack.pop_back() {
					Some(last) => {
						// last must be an opening
						if !last.open {
							panic!("LAST WAS CLOSE");
						}
						if !last.open || last.bracket != item.bracket {
							score += item.bracket.points();
							let expected = ChunkItem { bracket: last.bracket.clone(), open: false };
							print!("\terror at line {} column {}, found '{}' expected '{}'", line_index + 1, column_index + 1, item, expected);

							println!("");
							for stack_item in stack {
								print!("{}", stack_item);
							}
							println!("\n");
							break
						}
					},
					None => (),
				}
			} else {
				stack.push_back(item);
			}

		}
		println!("");
	}
	println!("error score: {}", score);
	Ok(())
}

fn part_2() -> aoc_input::Result {
	let lines = read_input_lines()?;
	let mut scores = Vec::<u64>::new();
	println!("==================================================================");
	println!("PART 2");

	for (line_index, line) in lines.filter_map(|line| line.ok()).enumerate() {
		let mut stack = std::collections::LinkedList::<ChunkItem>::new();
		for (column_index, character) in line.chars().enumerate() {
			let item: ChunkItem = character.try_into().expect("invlid character");
			print!("{}", item);

			if !item.open { // the current item is a closing one
				match stack.pop_back() {
					Some(last) => {
						// last must be an opening
						if !last.open {
							panic!("LAST WAS CLOSE");
						}
						if !last.open || last.bracket != item.bracket {
							let expected = ChunkItem { bracket: last.bracket.clone(), open: false };
							print!("\terror at line {} column {}, found '{}' expected '{}'", line_index + 1, column_index + 1, item, expected);

							println!("");
							for stack_item in &stack {
								print!("{}", stack_item);
							}
							println!("");
							stack.clear();
							break
						}
					},
					None => (),
				}
			} else {
				stack.push_back(item);
			}
		}
		// end of a line
		println!("");

		// incomplete line
		if !stack.is_empty() {
			print!("\tline {} is imcomplete", line_index + 1);
			println!("");
			/*
				): 1 point.
				]: 2 points.
				}: 3 points.
				>: 4 points.
			*/
			let current_score = stack.iter().rev().fold(0, |acc, current |
				acc * 5 + match current.bracket {
					Bracket::Parenthesis   => 1,
					Bracket::Squared       => 2,
					Bracket::Curly         => 3,
					Bracket::Angled        => 4,
				}
			);
			scores.push(current_score);
			for stack_item in &stack {
				print!("{}", stack_item);
			}
			println!("");
		}
	}
	scores.sort();
	let score = scores[scores.len() / 2];
	println!("{:?}", scores);
	println!("error score: {}", score);
	Ok(())
}

fn main() -> aoc_input::Result {
	part_1()?;
	part_2()
}
