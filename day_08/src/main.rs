/*
  0:      1:      2:      3:      4:
 aaaa    ....    aaaa    aaaa    ....
b    c  .    c  .    c  .    c  b    c
b    c  .    c  .    c  .    c  b    c
 ....    ....    dddd    dddd    dddd
e    f  .    f  e    .  .    f  .    f
e    f  .    f  e    .  .    f  .    f
 gggg    ....    gggg    gggg    ....

  5:      6:      7:      8:      9:
 aaaa    aaaa    aaaa    aaaa    aaaa
b    .  b    .  .    c  b    c  b    c
b    .  b    .  .    c  b    c  b    c
 dddd    dddd    ....    dddd    dddd
.    f  e    f  .    f  e    f  .    f
.    f  e    f  .    f  e    f  .    f
 gggg    gggg    ....    gggg    gggg

 Length:
 2 -> 1
 3 -> 7
 4 -> 4
 5 -> 2, 3, 5
 6 -> 0, 6, 9
 7 -> 8
 */

use std::collections::HashMap;

/// Takes a segment value and returns the simple digit if it is a simple one (1, 4, 7 or 8).
fn parse_simple_digits(text: &str) -> Option<u8> {
	match text.len() {
		2 => Some(1),
		3 => Some(7),
		4 => Some(4),
		7 => Some(8),
		_ => None
	}
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	let lines = aoc_utils::input::read_lines()?;
	let mut counter = 0;
	let mut is_output;
	for line in lines {
		is_output = false;
		let line = line?;
		for word in line.split_whitespace() {
			if !is_output {
				if word == "|" {
					is_output = true;
				}
			}
			else if parse_simple_digits(word).is_some() {
				counter += 1;
			}
		}
	}
	println!("Easy numbers count: {}", counter);
	Ok(())
}

#[derive(Debug)]
struct DigitParser {
	/// all parsed texts
	parsed_texts: HashMap<u8, String>,
	cde: [char; 3],
}

impl DigitParser {
	fn new() -> Self {
		return Self { parsed_texts: HashMap::new(), cde: [' '; 3]}
	}

	fn add_word(&mut self, word: &str) -> Option<u8> {
		let mut word: Vec<_> = word.chars().map(|c| c as u8).collect();
		word.sort();
		let word = String::from_utf8_lossy(&word[..]).to_string();

		// already has been parsed
		if let Some(d) = self.parsed_texts.iter().find(|(_, value)| *value == &word) {
			return Some(*d.0);
		}

		match parse_simple_digits(&word) {
			Some(digit) => { self.parsed_texts.insert(digit, String::from(word)); return Some(digit) },
			None => {
				match word.len() {
					5 => {
						if self.cde.contains(&' ') {
							return None;
						} else {
							let matching_count = word.chars().filter(|c| self.cde.contains(c)).count();
							let guessed = match matching_count {
								3 => Some(2),
								2 => Some(3),
								1 => Some(5),
								_ => None,
							};
							match guessed {
								Some(d) => { self.parsed_texts.insert(d, word); return Some(d); },
								None => ()
							}
						}
					},
					6 => {
						let last_segment = complementary_segments(&word).chars().next().unwrap();
						// add the complementary segment to the cde buffer, if no yet present
						match self.cde.iter().position(|c| c == &' ') {
							Some(position) => {
								self.cde[position] = last_segment;
							},
							None => ()
						}

						// 9
						if self.parsed_texts.get(&4).filter(|w| !w.contains(last_segment)).is_some() {
							self.parsed_texts.insert(9, word);
							return Some(9);
						}
						// 6
						if [1, 7].iter().filter_map(|n| self.parsed_texts.get(n)).any(|w| w.contains(last_segment)) {
							self.parsed_texts.insert(6, word);
							return Some(6);
						}
						// 0
						if self.parsed_texts.get(&5).filter(|w| w.contains(last_segment)).is_some() {
							self.parsed_texts.insert(0, word);
							return Some(0);
						}
					},
					_ => panic!("invalid word length")
				}
			}
		}

		None
	}
}

fn complementary_segments(word: &str) -> String {
	let mut result = String::new();
	for character in "abcdefg".chars() {
		if !word.contains(character) {
			result += &String::from(character);
		}
	}
	return result
}

fn resolve_not_found(parser: &mut DigitParser, not_found: Vec<&str>) {
	let mut new_not_found = Vec::new();
	for word in not_found.into_iter().rev() {
		if parser.add_word(&word).is_none() {
			new_not_found.push(word);
		}
	}

	if !new_not_found.is_empty() {
		resolve_not_found(parser, new_not_found);
	}
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	let lines = aoc_utils::input::read_lines()?;
	let mut is_output;
	let mut result = 0;
	for line in lines {
		is_output = false;
		let line = line?;
		let mut parser = DigitParser::new();
		let mut output = Vec::new();
		let mut not_found = Vec::new();

		for word in line.split_whitespace() {
			if !is_output {
				if word == "|" {
					is_output = true;
					resolve_not_found(&mut parser, not_found);
					not_found = Vec::new();
				} else {
					if parser.add_word(word).is_none() {
						not_found.push(word);
					}
				}
			}
			else {
				match parser.add_word(word) {
					Some(d) => output.push(d),
					None => {
						println!("{:?}", not_found);
						println!("{}\n{:?}", word, parser);
						panic!("did not find digit");
					}
				}
			}
		}
		println!("{:?}", output);

		for (i, digit) in output.iter().enumerate() {
			result += 10u32.pow(3 - i  as u32) * *digit as u32;
		}
	}
	println!("{}", result);
	Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
}
