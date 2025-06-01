enum SubmarineCommand {
	Down(i64),
	Up(i64),
	Forward(i64),
}

#[derive(Debug)]
enum SubmarineCommandParseError {
	CommandMissing,
	AmountMissing,
	UnknownCommand,
	InvalidAmount(std::num::ParseIntError),
}

impl std::fmt::Display for SubmarineCommandParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CommandMissing => write!(f, "submarine error: command is missing"),
            Self::AmountMissing => write!(f, "submarine error: amount is missing"),
            Self::UnknownCommand => write!(f, "submarine error: command not recognized"),
            Self::InvalidAmount(parse_int_error) => write!(f, "submarine error: invalid amount error = {}", parse_int_error)
        }
	}
}

impl std::error::Error for SubmarineCommandParseError {}

impl std::str::FromStr for SubmarineCommand {
	type Err = SubmarineCommandParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut words = text.split_whitespace();
		let command = match words.next() {
			Some(command) => command,
			None => return Err(Self::Err::CommandMissing),
		};
		let amount = match words.next() {
			Some(amount) => match amount.parse::<i64>() {
				Ok(amount) => amount,
				Err(error) => return Err(Self::Err::InvalidAmount(error)),
			},
			None => return Err(Self::Err::AmountMissing),
		};

		let command = match command {
			"down" => SubmarineCommand::Down(amount),
			"up" => SubmarineCommand::Up(amount),
			"forward" => SubmarineCommand::Forward(amount),
			_ => return Err(Self::Err::UnknownCommand),
		};
		Ok(command)
	}
}

fn part_1(commands: &[SubmarineCommand]) -> i64 {
	let mut position = 0;
	let mut depth = 0;

	for command in commands {
		match command {
			SubmarineCommand::Forward(amount) => position += amount,
			SubmarineCommand::Up(amount) => depth -= amount,
			SubmarineCommand::Down(amount) => depth += amount,
		}
	}

	position * depth
}

fn part_2(commands: &[SubmarineCommand]) -> i64 {
	let mut position = 0;
	let mut depth = 0;
	let mut aim = 0;

	for command in commands {
		match command {
			SubmarineCommand::Forward(amount) => {
				position += amount;
				depth += aim * amount
			}
			SubmarineCommand::Up(amount) => aim -= amount,
			SubmarineCommand::Down(amount) => aim += amount,
		}
	}

	position * depth
}

fn main() -> aoc_utils::Result {
	let submarine_commands: Vec<SubmarineCommand> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let position_score = part_1(&submarine_commands);
	println!(
		"position score: {}",
		aoc_utils::output::highlight(position_score)
	);

	let position_score = part_2(&submarine_commands);
	println!(
		"position score: {}",
		aoc_utils::output::highlight(position_score)
	);

	Ok(())
}
