use std::convert::TryFrom;

use day_21::game::{DiracDiceGame, RealDiracDiceGame, DICE_ROLLS_PER_TURN};

fn part_1(mut dirac_dice_game: DiracDiceGame) -> aoc_utils::Result<u32> {
	let mut turns_count = 1;
	while dirac_dice_game.play() {
		turns_count += 1;
	}
	Ok(DICE_ROLLS_PER_TURN as u32 * turns_count * dirac_dice_game.board_game.loser_score())
}

fn part_2(real_dirac_dice_game: RealDiracDiceGame) -> aoc_utils::Result<u64> {
	let victories = real_dirac_dice_game.play();
	eprintln!(
		"P1 wins {} | P2 wins {}",
		aoc_utils::output::highlight_soft(victories.player_1),
		aoc_utils::output::highlight_soft(victories.player_2)
	);
	Ok(std::cmp::max(victories.player_1, victories.player_2))
}

fn main() -> aoc_utils::Result {
	let game = DiracDiceGame::try_from(aoc_utils::input::read_lines()?)?;
	println!("Part 1: {}", aoc_utils::output::highlight(part_1(game)?));
	let game = RealDiracDiceGame::try_from(aoc_utils::input::read_lines()?)?;

	eprintln!();
	let before = std::time::Instant::now();
	println!("Part 2: {}", aoc_utils::output::highlight(part_2(game)?));
	eprintln!("elapsed: {:?}", before.elapsed());
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::convert::TryFrom;

	use super::{part_1, part_2, DiracDiceGame, RealDiracDiceGame};

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| part_1(DiracDiceGame::try_from(lines).expect("can not load dice game")),
			aoc_utils::test::ExampleInputFilePath::Default,
			739785,
		)
		.expect("could not parse example");
	}

	#[test]
	fn test_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| part_2(RealDiracDiceGame::try_from(lines).expect("can not load dice game")),
			aoc_utils::test::ExampleInputFilePath::Default,
			444356092776315,
		)
		.expect("could not parse example");
	}
}
