use std::collections::HashMap;

#[derive(Clone)]
struct NaivePolymerization {
	polymer_template: String,
	insertion_rules: HashMap<String, char>,
}
impl NaivePolymerization {
	fn load(mut lines: aoc_utils::input::Lines) -> aoc_utils::Result<Self> {
		let mut insertion_rules = HashMap::new();
		let polymer_template = lines
			.next()
			.expect("can not get the first line (polumerization template")?;
		let _ = lines.next();
		for line in lines {
			let line = line?;
			let mut components = line.split(" -> ");
			let input = String::from(components.next().unwrap());
			let output = components.next().unwrap().chars().next().unwrap();
			insertion_rules.insert(input, output);
		}

		Ok(Self {
			polymer_template,
			insertion_rules,
		})
	}

	fn step(&mut self) {
		let mut new_chain = String::new();
		new_chain.push(self.polymer_template.chars().next().unwrap());
		for i in 0..(self.polymer_template.len() - 1) {
			let current = String::from(&self.polymer_template[i..i + 2]);
			if let Some(output) = self.insertion_rules.get(&current) {
				new_chain.push(*output);
			}
			new_chain.push(current.chars().nth(1).unwrap());
		}
		self.polymer_template = new_chain;
	}
}

impl std::fmt::Display for NaivePolymerization {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		writeln!(f, "Template: {}", self.polymer_template)?;
		for (input, output) in &self.insertion_rules {
			writeln!(f, "{} => {}", input, output)?;
		}
		Ok(())
	}
}

struct Polymerization {
	first: char,
	last: char,
	insertion_rules: HashMap<String, Vec<String>>,
	counts: HashMap<String, usize>,
}

impl From<NaivePolymerization> for Polymerization {
	fn from(naive: NaivePolymerization) -> Self {
		let insertion_rules = naive
			.insertion_rules
			.into_iter()
			.map(|(key, output)| {
				(
					key.clone(),
					vec![
						format!("{}{}", key.chars().next().unwrap(), output),
						format!("{}{}", output, key.chars().nth(1).unwrap()),
					],
				)
			})
			.collect();
		let mut counts = HashMap::new();
		for i in 0..naive.polymer_template.len() - 1 {
			let current = String::from(&naive.polymer_template[i..i + 2]);
			match counts.get_mut(&current) {
				Some(count) => *count += 1,
				None => {
					counts.insert(current, 1);
				}
			}
		}
		Self {
			first: naive.polymer_template.chars().next().unwrap(),
			last: naive.polymer_template.chars().last().unwrap(),
			counts,
			insertion_rules,
		}
	}
}

impl Polymerization {
	fn step(&mut self) {
		let counts = &self.counts.clone().into_iter().collect::<Vec<_>>();
		for (input, input_count) in counts {
			if *input_count < 1 {
				continue;
			}
			// remove the input
			match self.counts.get_mut(input) {
				Some(count) => *count -= input_count,
				None => panic!("input not found"),
			}

			if let Some(outputs) = self.insertion_rules.get(input) {
				// add the output
				for output in outputs {
					match self.counts.get_mut(output) {
						Some(count) => *count += input_count,
						None => {
							self.counts.insert(output.clone(), *input_count);
						}
					}
				}
			}
		}
	}
}

fn part_1(mut polymerization: NaivePolymerization) -> usize {
	const STEPS: usize = 10;
	eprintln!("======");
	eprintln!("PART 1");
	eprintln!("======");
	eprintln!("{}", polymerization);
	for _ in 0..STEPS {
		polymerization.step();
	}
	let elements =
		polymerization
			.polymer_template
			.chars()
			.fold(HashMap::new(), |mut acc, current| {
				match acc.get_mut(&current) {
					Some(character) => *character += 1,
					None => {
						acc.insert(current, 1);
					}
				}
				acc
			});
	eprintln!("{:?}", elements);
	let least_frequent = elements.values().min().expect("no min");
	let most_frequent = elements.values().max().expect("no max");
	eprintln!(
		"{} - {} = {}",
		most_frequent,
		least_frequent,
		most_frequent - least_frequent
	);
	most_frequent - least_frequent
}

fn part_2(mut polymerization: Polymerization) -> u128 {
	const STEPS: usize = 40;
	eprintln!("======");
	eprintln!("PART 2");
	eprintln!("======");
	for _ in 0..STEPS {
		polymerization.step();
	}

	/* Count the occurences of each letter.
	 * They appear twice because of overlaps.
	 * Considering XABY:
	 * - 1 'XA'
	 * - 1 'AB'
	 * - 1 'BY'
	 * so the number of by only dividing by 2 would be:
	 * - 'A' is 2 / 2 = 1
	 * - 'B' is 2 / 2 = 1
	 * - 'Y' is 1 / 2 = 0
	 * - 'X' is 1 / 2 = 0
	 *
	 * The first and last letters must therefore be incremented by one, as they do not are not overlapping.
	 */
	let counts = polymerization
		.counts
		.iter()
		.fold(HashMap::new(), |mut acc, current| {
			let first_char = current.0.chars().next().unwrap();
			let second_char = current.0.chars().nth(1).unwrap();
			match acc.get_mut(&first_char) {
				Some(count) => *count += *current.1 as u128,
				None => {
					acc.insert(first_char, *current.1 as u128);
				}
			}
			match acc.get_mut(&second_char) {
				Some(count) => *count += *current.1 as u128,
				None => {
					acc.insert(second_char, *current.1 as u128);
				}
			}
			acc
		});

	let letters_to_increment_by_one = [polymerization.first, polymerization.last];
	let counts = counts
		.into_iter()
		.map(|(key, count)| {
			(
				key,
				count / 2
					+ if letters_to_increment_by_one.contains(&key) {
						1
					} else {
						0
					},
			)
		})
		.collect::<HashMap<_, _>>();
	let least_frequent = counts.values().min().expect("no min");
	let most_frequent = counts.values().max().expect("no max");
	eprintln!("{:?}", counts);
	eprintln!(
		"{} - {} = {}",
		most_frequent,
		least_frequent,
		most_frequent - least_frequent
	);
	most_frequent - least_frequent
}

fn main() -> aoc_utils::Result {
	let naive_polymerization = NaivePolymerization::load(aoc_utils::input::read_lines()?)?;
	let polymerization = naive_polymerization.clone().into();
	let elements_quantity_span = part_1(naive_polymerization);
	println!(
		"elements quantity span: {}",
		aoc_utils::output::highlight(elements_quantity_span)
	);

	let elements_quantity_span = part_2(polymerization);
	println!(
		"elements quantity span: {}",
		aoc_utils::output::highlight(elements_quantity_span)
	);

	Ok(())
}
