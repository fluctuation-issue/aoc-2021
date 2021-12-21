pub const DICE_ROLLS_PER_TURN: u8 = 3;
const MAX_SCORE: u32 = 1000;
const REAL_MAX_SCORE: u32 = 21;

#[derive(Clone)]
pub struct BoardGame {
	player_1_position: u32,
	player_1_score: u32,
	player_1_turn: bool,
	player_2_position: u32,
	player_2_score: u32,
	max_score: u32
}

impl BoardGame {
	fn play(&mut self, player_advance_by: u32) -> bool {
		if self.player_1_turn {
			self.player_1_position = (self.player_1_position - 1 + player_advance_by) % 10 + 1;
			self.player_1_score += self.player_1_position as u32;
			if self.player_1_wins() {
				return false
			}
		} else {
			self.player_2_position = (self.player_2_position - 1 + player_advance_by) % 10 + 1;
			self.player_2_score += self.player_2_position as u32;
			if self.player_2_score + 1 > self.max_score {
				return false
			}
		}
		self.player_1_turn = !self.player_1_turn;
		true
	}

	pub fn loser_score(&self) -> u32 {
		if self.player_1_wins() { self.player_2_score } else { self.player_1_score }
	}

	fn player_1_wins(&self) -> bool {
		self.player_1_score + 1 > self.max_score
	}
}

pub struct DiracDiceGame {
	pub board_game: BoardGame,
	dice: Box<dyn Dice>,
}

impl DiracDiceGame {
	pub fn play(&mut self) -> bool {
		let mut player_advance_by = 0;
		for _ in 0..DICE_ROLLS_PER_TURN {
			player_advance_by += self.dice.roll();
		}
		self.board_game.play(player_advance_by)
	}
}

impl std::convert::TryFrom<aoc_utils::Lines> for DiracDiceGame {
	type Error = Box<dyn std::error::Error>;
	fn try_from(mut lines: aoc_utils::Lines) -> aoc_utils::Result<Self> {
		let player_1_position = lines.next().expect("first line")?.split(":").nth(1).map(|component| component.trim().parse::<u32>()).expect("player position must be separated with a ':'")?;
		let player_2_position = lines.next().expect("first line")?.split(":").nth(1).map(|component| component.trim().parse::<u32>()).expect("player position must be separated with a ':'")?;
		let board_game = BoardGame { player_1_position, player_1_score: 0, player_1_turn: true, player_2_position, player_2_score: 0, max_score: MAX_SCORE };
		Ok(DiracDiceGame { board_game, dice: Box::new(DiracDice::default()) })
	}
}

trait Dice {
	fn roll(&mut self) -> u32;
}

struct DiracDice {
	counter: u32,
}

impl Default for DiracDice {
	fn default() -> Self {
		Self { counter: 0 }
	}
}

impl Dice for DiracDice {
	fn roll(&mut self) -> u32 {
		self.counter += 1;
		if self.counter > 100 {
			self.counter = 1;
		}
		self.counter
	}
}

pub struct RealDiracDiceGame {
   game: BoardGame,
}

#[derive(Clone)]
pub struct Victories {
	pub player_1: u64,
	pub player_2: u64,
}

impl std::ops::AddAssign for Victories {
	fn add_assign(&mut self, other: Self) {
		*self = Self { player_1: self.player_1 + other.player_1, player_2: self.player_2 + other.player_2 }
	}
}

impl std::ops::Mul<u64> for &Victories {
	type Output = Victories;
	fn mul(self, coefficient: u64) -> Self::Output {
		Victories { player_1: self.player_1 * coefficient, player_2: self.player_2 * coefficient }
	}
}

impl std::convert::TryFrom<aoc_utils::Lines> for RealDiracDiceGame {
	type Error = Box<dyn std::error::Error>;
	fn try_from(lines: aoc_utils::Lines) -> aoc_utils::Result<Self> {
		let mut game = DiracDiceGame::try_from(lines)?;
		game.board_game.max_score = REAL_MAX_SCORE;
		Ok(Self { game: game.board_game })
	}
}

impl RealDiracDiceGame {
	pub fn play(&self) -> Victories {
		let weighted_steps = compute_weighted_steps();
		let mut cache = RealDiracDiceGameCache::new();
		play_real_dice_game(&mut cache, &weighted_steps, self.game.clone(), 1)
	}
}

#[derive(Hash,Eq,PartialEq)]
struct RealDiracDiceGameCacheState
{
	player_1_position: u32,
	player_2_position: u32,
	player_1_score: u32,
	player_2_score: u32,
	player_1_turn: bool,
}

type RealDiracDiceGameCache = std::collections::HashMap<RealDiracDiceGameCacheState, Victories>;
type WeightedSteps = std::collections::HashMap::<u32, u64>;

fn compute_weighted_steps() -> WeightedSteps {
	let mut coefficients = std::collections::HashMap::new();
	for i in 0..27 {
		let one = i / 9 + 1;
		let two = (i / 3) % 3 + 1;
		let three = i % 3 + 1;
		let sum = one + two + three;
		match coefficients.get_mut(&sum) {
			Some(sum) => *sum += 1,
			None => { coefficients.insert(sum, 1); }
		}
	}
	coefficients
}

fn play_real_dice_game(cache: &mut RealDiracDiceGameCache, weighted_steps: &WeightedSteps, game: BoardGame, global_weight: u64) -> Victories {
	let cache_state = RealDiracDiceGameCacheState { player_1_position: game.player_1_position, player_2_position: game.player_2_position, player_1_score: game.player_1_score, player_2_score: game.player_2_score, player_1_turn: game.player_1_turn };
	match cache.get(&cache_state) {
		Some(victories) => victories * global_weight,
		None => {
			let mut victories = Victories { player_1: 0, player_2: 0 };
			for (step, weight) in weighted_steps {
				let mut current_game = game.clone();
				if !current_game.play(*step) {
					if current_game.player_1_wins() {
						victories.player_1 += *weight;
					} else {
						victories.player_2 += *weight;
					}
				} else {
					victories += play_real_dice_game(cache, weighted_steps, current_game, *weight);
				}
			}
			cache.insert(cache_state, victories.clone());
			&victories * global_weight
		}
	}
}
