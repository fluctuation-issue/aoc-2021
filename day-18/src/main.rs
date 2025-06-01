use std::str::FromStr;

use day_18::snail;

fn make_snail_numbers_sum(
	mut numbers: Vec<snail::SnailNumber>,
) -> std::rc::Rc<std::cell::RefCell<snail::SnailNode>> {
	assert!(
		numbers.len() > 1,
		"not enought numbers to compute their sum"
	);
	let first = numbers.remove(0) + numbers.remove(0);
	numbers
		.into_iter()
		.fold(first, |acc, current| acc + current)
}

fn part_1(lines: &[String]) {
	let numbers = lines
		.iter()
		.map(|line| snail::SnailNumber::from_str(line))
		.collect::<Result<Vec<_>, _>>()
		.unwrap();
	let sum = make_snail_numbers_sum(numbers);
	eprintln!("Sum: {}", sum.borrow());
	println!(
		"Magnitude: {}",
		aoc_utils::output::highlight(sum.borrow().magnitude())
	);
}

fn compute_sum_magnitude(lhs_line: &str, rhs_line: &str) -> aoc_utils::Result<u32> {
	let lhs = snail::SnailNumber::from_str(lhs_line)?;
	let rhs = snail::SnailNumber::from_str(rhs_line)?;
	Ok((lhs + rhs).borrow().magnitude())
}

fn compute_max_magnitude<S: AsRef<str>>(lines: &[S]) -> aoc_utils::Result<(u32, usize, usize)> {
	let mut max_magnitude = 0;
	let (mut max_lhs_index, mut max_rhs_index) = (0, 0);
	for (lhs_index, lhs) in lines.iter().enumerate() {
		for (rhs_index, rhs) in lines[lhs_index + 1..].iter().enumerate() {
			let rhs_index = rhs_index + lhs_index + 1;
			let current_magnitude = compute_sum_magnitude(lhs.as_ref(), rhs.as_ref())?;
			if current_magnitude > max_magnitude {
				max_magnitude = current_magnitude;
				max_lhs_index = lhs_index;
				max_rhs_index = rhs_index;
			}
			let current_magnitude = compute_sum_magnitude(rhs.as_ref(), lhs.as_ref())?;
			if current_magnitude > max_magnitude {
				max_magnitude = current_magnitude;
				max_lhs_index = rhs_index;
				max_rhs_index = lhs_index;
			}
		}
	}
	Ok((max_magnitude, max_lhs_index, max_rhs_index))
}

fn part_2(lines: &[String]) -> aoc_utils::Result {
	let (max_magnitude, max_lhs_index, max_rhs_index) = compute_max_magnitude(lines)?;
	println!(
		"Max magnitude: {}",
		aoc_utils::output::highlight(max_magnitude)
	);
	eprintln!("Lhs: {} {}", max_lhs_index, lines[max_lhs_index]);
	eprintln!("Rhs: {} {}", max_rhs_index, lines[max_rhs_index]);
	Ok(())
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	part_1(&lines);
	part_2(&lines)
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::{compute_max_magnitude, make_snail_numbers_sum};
	use day_18::snail;

	fn assert_snail_addition_equals(numbers_to_add: Vec<&str>, expected: &str) {
		let expected =
			snail::SnailNumber::from_str(expected).expect("can not parse expected snail number");
		let numbers = numbers_to_add
			.into_iter()
			.map(|line| {
				snail::SnailNumber::from_str(line).expect("can not parse snail number line")
			})
			.collect::<Vec<_>>();
		let sum = make_snail_numbers_sum(numbers);
		assert_eq!(sum.borrow().to_string(), expected.to_string());
	}

	#[test]
	fn example_1() {
		assert_snail_addition_equals(
			vec!["[1,1]", "[2,2]", "[3,3]", "[4,4]"],
			"[[[[1,1],[2,2]],[3,3]],[4,4]]",
		);
	}

	#[test]
	fn example_2() {
		assert_snail_addition_equals(
			vec!["[1,1]", "[2,2]", "[3,3]", "[4,4]", "[5,5]"],
			"[[[[3,0],[5,3]],[4,4]],[5,5]]",
		);
	}

	#[test]
	fn example_3() {
		assert_snail_addition_equals(
			vec!["[1,1]", "[2,2]", "[3,3]", "[4,4]", "[5,5]", "[6,6]"],
			"[[[[5,0],[7,4]],[5,5]],[6,6]]",
		);
	}

	#[test]
	fn example_4() {
		assert_snail_addition_equals(
			vec!["[[[[4,3],4],4],[7,[[8,4],9]]]", "[1,1]"],
			"[[[[0,7],4],[[7,8],[6,0]]],[8,1]]",
		);
	}

	#[test]
	fn big_example_1() {
		assert_snail_addition_equals(
			vec![
				"[[[0,[4,5]],[0,0]],[[[4,5],[2,6]],[9,5]]]",
				"[7,[[[3,7],[4,3]],[[6,3],[8,8]]]]",
			],
			"[[[[4,0],[5,4]],[[7,7],[6,0]]],[[8,[7,7]],[[7,9],[5,0]]]]",
		);
	}

	#[test]
	fn big_example_2() {
		assert_snail_addition_equals(
			vec![
				"[[[[4,0],[5,4]],[[7,7],[6,0]]],[[8,[7,7]],[[7,9],[5,0]]]]",
				"[[2,[[0,8],[3,4]]],[[[6,7],1],[7,[1,6]]]]",
			],
			"[[[[6,7],[6,7]],[[7,7],[0,7]]],[[[8,7],[7,7]],[[8,8],[8,0]]]]",
		);
	}

	#[test]
	fn big_example_3() {
		assert_snail_addition_equals(
			vec![
				"[[[[6,7],[6,7]],[[7,7],[0,7]]],[[[8,7],[7,7]],[[8,8],[8,0]]]]",
				"[[[[2,4],7],[6,[0,5]]],[[[6,8],[2,8]],[[2,1],[4,5]]]]",
			],
			"[[[[7,0],[7,7]],[[7,7],[7,8]]],[[[7,7],[8,8]],[[7,7],[8,7]]]]",
		);
	}

	#[test]
	fn big_example_4() {
		assert_snail_addition_equals(
			vec![
				"[[[[7,0],[7,7]],[[7,7],[7,8]]],[[[7,7],[8,8]],[[7,7],[8,7]]]]",
				"[7,[5,[[3,8],[1,4]]]]",
			],
			"[[[[7,7],[7,8]],[[9,5],[8,7]]],[[[6,8],[0,8]],[[9,9],[9,0]]]]",
		);
	}

	#[test]
	fn big_example_5() {
		assert_snail_addition_equals(
			vec![
				"[[[[7,7],[7,8]],[[9,5],[8,7]]],[[[6,8],[0,8]],[[9,9],[9,0]]]]",
				"[[2,[2,2]],[8,[8,1]]]",
			],
			"[[[[6,6],[6,6]],[[6,0],[6,7]]],[[[7,7],[8,9]],[8,[8,1]]]]",
		);
	}

	#[test]
	fn big_example_6() {
		assert_snail_addition_equals(
			vec![
				"[[[[6,6],[6,6]],[[6,0],[6,7]]],[[[7,7],[8,9]],[8,[8,1]]]]",
				"[2,9]",
			],
			"[[[[6,6],[7,7]],[[0,7],[7,7]]],[[[5,5],[5,6]],9]]",
		);
	}

	#[test]
	fn big_example_7() {
		assert_snail_addition_equals(
			vec![
				"[[[[6,6],[7,7]],[[0,7],[7,7]]],[[[5,5],[5,6]],9]]",
				"[1,[[[9,3],9],[[9,0],[0,7]]]]",
			],
			"[[[[7,8],[6,7]],[[6,8],[0,8]]],[[[7,7],[5,0]],[[5,5],[5,6]]]]",
		);
	}

	#[test]
	fn big_example_8() {
		assert_snail_addition_equals(
			vec![
				"[[[[7,8],[6,7]],[[6,8],[0,8]]],[[[7,7],[5,0]],[[5,5],[5,6]]]]",
				"[[[5,[7,4]],7],1]",
			],
			"[[[[7,7],[7,7]],[[8,7],[8,7]]],[[[7,0],[7,7]],9]]",
		);
	}

	#[test]
	fn big_example_9() {
		assert_snail_addition_equals(
			vec![
				"[[[[7,7],[7,7]],[[8,7],[8,7]]],[[[7,0],[7,7]],9]]",
				"[[[[4,2],2],6],[8,7]]",
			],
			"[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]",
		);
	}

	#[test]
	#[ignore]
	fn big_example() {
		assert_snail_addition_equals(
			vec![
				"[[[0,[4,5]],[0,0]],[[[4,5],[2,6]],[9,5]]]",
				"[7,[[[3,7],[4,3]],[[6,3],[8,8]]]]",
				"[[2,[[0,8],[3,4]]],[[[6,7],1],[7,[1,6]]]]",
				"[[[[2,4],7],[6,[0,5]]],[[[6,8],[2,8]],[[2,1],[4,5]]]]",
				"[7,[5,[[3,8],[1,4]]]]",
				"[[2,[2,2]],[8,[8,1]]]",
				"[2,9]",
				"[1,[[[9,3],9],[[9,0],[0,7]]]]",
				"[[[5,[7,4]],7],1]",
				"[[[[4,2],2],6],[8,7]]",
			],
			"[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]",
		);
	}

	#[test]
	fn test_homework_magnitude() {
		let numbers_to_add = vec![
			"[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]",
			"[[[5,[2,8]],4],[5,[[9,9],0]]]",
			"[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]",
			"[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]",
			"[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]",
			"[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]",
			"[[[[5,4],[7,7]],8],[[8,3],8]]",
			"[[9,3],[[9,9],[6,[4,9]]]]",
			"[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]",
			"[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]",
		];
		let numbers = numbers_to_add
			.into_iter()
			.map(|line| {
				snail::SnailNumber::from_str(line).expect("can not parse snail number line")
			})
			.collect::<Vec<_>>();
		let sum = make_snail_numbers_sum(numbers);
		assert_eq!(sum.borrow().magnitude(), 4140);
	}

	#[test]
	fn test_homework_max_magnitude() {
		let numbers_to_add = vec![
			"[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]",
			"[[[5,[2,8]],4],[5,[[9,9],0]]]",
			"[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]",
			"[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]",
			"[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]",
			"[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]",
			"[[[[5,4],[7,7]],8],[[8,3],8]]",
			"[[9,3],[[9,9],[6,[4,9]]]]",
			"[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]",
			"[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]",
		];
		let (max_magnitude, max_lhs_index, max_rhs_index) =
			compute_max_magnitude(&numbers_to_add).expect("can not parse snail number line");
		assert_eq!(max_magnitude, 3993);
		assert_eq!(max_lhs_index, 8);
		assert_eq!(
			numbers_to_add[max_lhs_index],
			"[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]"
		);
		assert_eq!(max_rhs_index, 0);
		assert_eq!(
			numbers_to_add[max_rhs_index],
			"[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]"
		);
	}
}
