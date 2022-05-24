pub enum AluInstruction {
	Input(Register),
	Add(Register, PlaceholderValue),
	Mod(Register, PlaceholderValue),
	Div(Register, PlaceholderValue),
	Mul(Register, PlaceholderValue),
	Eql(Register, PlaceholderValue),
}

pub type Register = char;

pub enum PlaceholderValue {
	Register(Register),
	Constant(i32),
}

#[derive(Debug)]
pub enum ParseAluInstructionError {
	InstructionUnknown(String),
	InstructionMissing,
	RegisterMissing,
	RegisterTooLong,
	RegisterOutOfRange,
	ArgumentMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseAluInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::InstructionUnknown(instruction) => {
				write!(f, "instruction `{}` is not known", instruction)
			}
			Self::InstructionMissing => write!(f, "instruction is missing"),
			Self::RegisterMissing => write!(f, "register is missing"),
			Self::RegisterTooLong => write!(f, "register is too long"),
			Self::RegisterOutOfRange => write!(f, "register is out of range"),
			Self::ArgumentMissing => write!(f, "argument is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseAluInstructionError {}

impl std::str::FromStr for AluInstruction {
	type Err = ParseAluInstructionError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut words = input.split_whitespace();
		let instruction = words.next().ok_or(Self::Err::InstructionMissing)?;
		let register = parse_register(words.next().ok_or(Self::Err::RegisterMissing)?)?;
		match instruction {
			"inp" => Ok(Self::Input(register)),
			"add" => {
				let placeholder_value = parse_placeholder_value(&mut words)?;
				Ok(Self::Add(register, placeholder_value))
			}
			"mod" => {
				let placeholder_value = parse_placeholder_value(&mut words)?;
				Ok(Self::Mod(register, placeholder_value))
			}
			"div" => {
				let placeholder_value = parse_placeholder_value(&mut words)?;
				Ok(Self::Div(register, placeholder_value))
			}
			"mul" => {
				let placeholder_value = parse_placeholder_value(&mut words)?;
				Ok(Self::Mul(register, placeholder_value))
			}
			"eql" => {
				let placeholder_value = parse_placeholder_value(&mut words)?;
				Ok(Self::Eql(register, placeholder_value))
			}
			_ => Err(Self::Err::InstructionUnknown(String::from(instruction))),
		}
	}
}

fn parse_register(word: &str) -> Result<Register, ParseAluInstructionError> {
	if word.len() > 1 {
		Err(ParseAluInstructionError::RegisterTooLong)
	} else {
		let letter = word.chars().next().unwrap();
		if !('w'..='z').contains(&letter) {
			Err(ParseAluInstructionError::RegisterOutOfRange)
		} else {
			Ok(letter)
		}
	}
}

fn parse_placeholder_value<'a, I: std::iter::Iterator<Item = &'a str>>(
	iterator: &mut I,
) -> Result<PlaceholderValue, ParseAluInstructionError> {
	let placeholder_value_string = iterator
		.next()
		.ok_or(ParseAluInstructionError::ArgumentMissing)?;
	let is_numeric = (placeholder_value_string.starts_with('-')
		&& placeholder_value_string[1..]
			.chars()
			.all(|character| character.is_ascii_digit()))
		|| placeholder_value_string
			.chars()
			.all(|character| character.is_ascii_digit());
	if is_numeric {
		let number = placeholder_value_string
			.parse::<i32>()
			.map_err(ParseAluInstructionError::ParseInt)?;
		Ok(PlaceholderValue::Constant(number))
	} else {
		parse_register(placeholder_value_string).map(PlaceholderValue::Register)
	}
}
