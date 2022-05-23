use std::collections::HashSet;

#[derive(Clone)]
struct Image {
	enhancement: Vec<bool>,
	cells: HashSet<(i32, i32)>,
	record_lit: bool,
}

fn is_lit(character: char) -> bool {
	match character {
		'#' => true,
		'.' => false,
		_ => panic!("unexpected enhancement character"),
	}
}

impl Image {
	fn load(mut lines: aoc_utils::Lines) -> Result<Self, Box<dyn std::error::Error>> {
		let enhancement: Vec<_> = lines
			.next()
			.expect("first line")?
			.chars()
			.map(is_lit)
			.collect();
		assert_eq!(enhancement.len(), 512);
		lines.next();
		let mut cells = HashSet::new();
		for (y, line) in lines.enumerate() {
			let line = line?;
			line.chars().enumerate().for_each(|(x, character)| {
				if is_lit(character) {
					cells.insert((x as i32, y as i32));
				}
			});
		}
		Ok(Self {
			enhancement,
			cells,
			record_lit: true,
		})
	}

	fn neighbours_indexes(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
		(0..9)
			.map(|i| {
				let offset_x: i32 = (i % 3) - 1;
				let offset_y: i32 = (i / 3) - 1;
				(x + offset_x, y + offset_y)
			})
			.collect()
	}

	fn enhance(&mut self) {
		// toggle the recorded cells if unlit cells becomes lit and vice-versa
		let new_record_lit = if self.enhancement[0] && !self.enhancement[self.enhancement.len() - 1]
		{
			!self.record_lit
		} else {
			self.record_lit
		};

		let mut new_cells = HashSet::new();

		let (min_x, max_x, min_y, max_y) = self.boundaries();
		for y in min_y - 1..max_y + 2 {
			for x in min_x - 1..max_x + 2 {
				let enhancement_rule_index =
					self.neighbours_indexes(x, y).iter().fold(0, |acc, (x, y)| {
						(acc << 1) | if self.is_lit(*x, *y) { 1 } else { 0 }
					});
				let should_lit = self.enhancement[enhancement_rule_index];
				if should_lit == new_record_lit {
					new_cells.insert((x, y));
				}
			}
		}
		self.record_lit = new_record_lit;
		self.cells = new_cells;
	}

	fn lit(&self) -> usize {
		assert!(self.record_lit, "infinite lit count");
		self.cells.len()
	}

	fn is_lit(&self, x: i32, y: i32) -> bool {
		if self.record_lit {
			self.cells.contains(&(x, y))
		} else {
			!self.cells.contains(&(x, y))
		}
	}

	fn boundaries(&self) -> (i32, i32, i32, i32) {
		self.cells.iter().fold(
			(i32::MAX, i32::MIN, i32::MAX, i32::MIN),
			|(min_x, max_x, min_y, max_y), (x, y)| {
				(
					std::cmp::min(min_x, *x),
					std::cmp::max(max_x, *x),
					std::cmp::min(min_y, *y),
					std::cmp::max(max_y, *y),
				)
			},
		)
	}
}

impl std::fmt::Display for Image {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let (min_x, max_x, min_y, max_y) = self.boundaries();
		if self.record_lit {
			for y in min_y..max_y + 1 {
				for x in min_x..max_x + 1 {
					write!(f, "{}", if self.is_lit(x, y) { '#' } else { '.' })?;
				}
				writeln!(f)?;
			}
		} else {
			for _ in min_x - 1..max_x + 2 {
				write!(f, "=")?;
			}
			writeln!(f)?;
			for y in min_y..max_y + 1 {
				write!(f, "|")?;
				for x in min_x..max_x + 1 {
					write!(f, "{}", if self.is_lit(x, y) { '#' } else { '.' })?;
				}
				writeln!(f, "|")?;
			}
			for _ in min_x - 1..max_x + 2 {
				write!(f, "=")?;
			}
		}
		Ok(())
	}
}

fn part_1(mut image: Image) {
	println!("{}", image);
	image.enhance();
	println!("{}", image);
	image.enhance();
	println!("{}", image);
	println!("Lit: {}", aoc_utils::output::highlight(image.lit()));
}

fn part_2(mut image: Image) {
	const ENHANCEMENTS: i32 = 50;
	for _ in 0..ENHANCEMENTS {
		image.enhance();
	}
	println!("Lit: {}", aoc_utils::output::highlight(image.lit()));
}

fn main() -> aoc_utils::Result {
	let image = Image::load(aoc_utils::input::read_lines()?)?;
	part_1(image.clone());
	part_2(image);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::Image;
	#[test]
	fn example_2() {
		let lines = aoc_utils::input::read_lines_from_file("../day_20/puzzle/example_2.txt")
			.expect("input file not found");
		let mut image = Image::load(lines).expect("can not parse input image");
		image.enhance();
		image.enhance();
		assert_eq!(image.lit(), 5326);
	}
}
