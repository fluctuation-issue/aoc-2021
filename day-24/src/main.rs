use day_24::{AluInstruction, PlaceholderValue, Register};

struct AluInput {
	inputs: Vec<i64>,
}

impl AluInput {
	fn new(inputs: &[i64]) -> Self {
		Self {
			inputs: inputs.iter().rev().copied().collect(),
		}
	}

	fn get_input(&mut self) -> i64 {
		self.inputs.pop().unwrap()
	}
}

fn execute_instruction(
	instruction: &AluInstruction,
	registers: &mut [i64; 4],
	input: &mut AluInput,
) {
	fn get_register_index(register: Register) -> usize {
		(register as u8 - b'w') as usize
	}

	fn get_placeholder_value(placeholder_value: &PlaceholderValue, registers: &[i64; 4]) -> i64 {
		match placeholder_value {
			PlaceholderValue::Constant(c) => *c as i64,
			PlaceholderValue::Register(register) => registers[get_register_index(*register)],
		}
	}

	match instruction {
		AluInstruction::Input(register) => {
			registers[get_register_index(*register)] = input.get_input();
		}
		AluInstruction::Add(register, placeholder_value) => {
			let argument = get_placeholder_value(placeholder_value, registers);
			registers[get_register_index(*register)] += argument;
		}
		AluInstruction::Mul(register, placeholder_value) => {
			let argument = get_placeholder_value(placeholder_value, registers);
			registers[get_register_index(*register)] *= argument;
		}
		AluInstruction::Div(register, placeholder_value) => {
			let argument = get_placeholder_value(placeholder_value, registers);
			assert!(argument != 0);
			registers[get_register_index(*register)] /= argument;
		}
		AluInstruction::Mod(register, placeholder_value) => {
			let argument = get_placeholder_value(placeholder_value, registers);
			assert!(argument > 0);
			registers[get_register_index(*register)] %= argument;
		}
		AluInstruction::Eql(register, placeholder_value) => {
			let argument = get_placeholder_value(placeholder_value, registers);
			let register_value = registers[get_register_index(*register)];
			registers[get_register_index(*register)] =
				if register_value == argument { 1 } else { 0 };
		}
	}
}

fn execute_instructions(instructions: &[AluInstruction], input: &[i64]) {
	let mut input = AluInput::new(input);
	let mut registers = [0i64; 4];
	let mut len = input.inputs.len();
	for instruction in instructions {
		execute_instruction(instruction, &mut registers, &mut input);

		if input.inputs.len() < len {
			len = input.inputs.len();
			println!("{}, z: {}", len, registers[3]);
		}
	}

	if registers[3] == 0 {
		println!("match!");
	} else {
		println!("does not match :(");
		println!("{}", registers[3]);
	}
}

fn main() -> aoc_utils::Result {
	let instructions: Vec<AluInstruction> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	// let input = &[9, 8, 9, 9, 8, 5, 1, 9, 5, 9, 6, 9, 9, 7];
	let input = &[3, 1, 5, 2, 1, 1, 1, 9, 1, 5, 1, 4, 2, 1];
	assert_eq!(input[3], input[4] + 1);
	assert_eq!(input[2], input[5] + 4);
	assert_eq!(input[6] + 8, input[7]);
	assert_eq!(input[8] + 4, input[9]);
	assert_eq!(input[10] + 3, input[11]);
	assert_eq!(input[1] + 1, input[12]);
	assert_eq!(input[0], input[13] + 2);

	print!("attempting with number: ");
	for c in input {
		print!("{}", c);
	}
	println!();

	execute_instructions(&instructions, input);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2};

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			part_1,
			aoc_utils::test::ExampleInputFilePath::Default,
			1,
		)
		.expect("could not parse example for part 1");
	}

	#[test]
	fn test_example_part_2() {
		aoc_utils::test::assert_solution_from_example(
			part_2,
			aoc_utils::test::ExampleInputFilePath::Default,
			2,
		)
		.expect("could not parse example for part 2");
	}
}
