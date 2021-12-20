use std::str::FromStr;

use aoc_input::read_input_lines;

enum SubmarineCommand
{
	Down(i64),
	Up(i64),
	Forward(i64),
}

#[derive(Debug)]
enum SubmarineCommandParseError
{
	CommandMissing,
	AmountMissing,
	UnknownCommand,
	InvalidAmount(std::num::ParseIntError)
}

impl std::fmt::Display for SubmarineCommandParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{:?}", self)
	}
}

impl std::error::Error for SubmarineCommandParseError {}

impl std::str::FromStr for SubmarineCommand {
	type Err=SubmarineCommandParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut words = text.split_whitespace();
		let command = match words.next() {
			Some(command) => command,
			None => return Err(Self::Err::CommandMissing)
		};
		let amount = match words.next() {
			Some(amount) => match amount.parse::<i64>() {
				Ok(amount) => amount,
				Err(error) => return Err(Self::Err::InvalidAmount(error))
			},
			None => return Err(Self::Err::AmountMissing)
		};

		let command = match command {
			"down" => SubmarineCommand::Down(amount),
			"up" => SubmarineCommand::Up(amount),
			"forward" => SubmarineCommand::Forward(amount),
			_ => return Err(Self::Err::UnknownCommand)
		};
		Ok(command)
	}
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
	let mut position = 0;
	let mut depth = 0;

	for line in read_input_lines()? {
		let line = line?;
		let command = SubmarineCommand::from_str(&line)?;
		match command {
			SubmarineCommand::Forward(amount) => position += amount,
			SubmarineCommand::Up(amount) => depth -= amount,
			SubmarineCommand::Down(amount) => depth += amount,
		}
	}

	println!("Position: {} / depth: {}\nResult: {}", position, depth, position * depth);
	Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
	let mut position = 0;
	let mut depth = 0;
	let mut aim = 0;

	for line in read_input_lines()? {
		let line = line?;
		let command = SubmarineCommand::from_str(&line)?;
		match command {
			SubmarineCommand::Forward(amount) => { position += amount; depth += aim * amount },
			SubmarineCommand::Up(amount) => aim -= amount,
			SubmarineCommand::Down(amount) => aim += amount,
		}
	}

	println!("Position: {} / depth: {}\nResult: {}", position, depth, position * depth);
	Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	part_1()?;
	part_2()
}
