use std::str::FromStr;

#[derive(Debug)]
struct TargetArea {
	x: i32,
	y: i32,
	width: i32,
	height: i32,
}

impl TargetArea {
	fn load() -> Result<Self, Box<dyn std::error::Error>> {
		let mut lines = aoc_utils::input::read_lines()?;
		let line = lines.next().expect("can not read the first line")?;
		let result = TargetArea::from_str(&line)?;
		assert!(result.x > 0, "x must be positive");
		Ok(result)
	}

	fn inside(&self, x: i32, y: i32) -> bool {
		x > self.x - 1
			&& x < self.x + self.width + 1
			&& y > self.y - 1
			&& y < self.y + self.height + 1
	}
}

#[derive(Debug)]
enum TargetAreaParseError {
	Missing,
}

impl std::fmt::Display for TargetAreaParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{:?}", self)
	}
}

impl std::error::Error for TargetAreaParseError {}

impl std::str::FromStr for TargetArea {
	type Err = TargetAreaParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let points = text
			.split(',')
			.filter_map(|components| {
				components.split('=').nth(1).map(|point| {
					point
						.split("..")
						.map(|n| n.parse::<i32>().expect("must be an integer"))
						.collect::<Vec<_>>()
				})
			})
			.collect::<Vec<_>>();
		if points.len() != 2 || points[0].len() != 2 || points[1].len() != 2 {
			return Err(Self::Err::Missing);
		}

		let (x, y) = (points[0][0], points[1][0]);
		let (target_x, target_y) = (points[0][1], points[1][1]);
		Ok(TargetArea {
			x,
			y,
			width: target_x - x,
			height: target_y - y,
		})
	}
}

enum LandPoint {
	Over,
	Under,
	Inside(i32),
}

// =
// X
// =
// find the min X
// s(n) = n * (n + 1) / 2 = (n^2 + n) / 2
// n^2 + n - 2 * s(n) = 0
//
// d = b^2 - 4 a * c = 1 - 4 * 1 * [ -2 s(n) ] = 1 + 8 s(n)
// r1 = (-b + v(d)) / 2a = (-1 + v(1 + 8 s(n))) / 2
// r2 = (-b - v(d)) / 2a = (-1 - v(1 + 8 s(n))) / 2
//
// MAX X = x + width
//
// =
// Y
// =
// y(t) = y0 * t - ((t - 1) * ((t - 1) + 1)) / 2
//      = y0 * t - ((t - 1) * t) / 2
//      = y0 * t - (t^2 - t) / 2
//      = -1/2 t^2 + (y0 + 1/2) t
fn part_1(target_area: &TargetArea) {
	fn emulate_launch(
		mut velocity_x: i32,
		mut velocity_y: i32,
		target_area: &TargetArea,
	) -> LandPoint {
		let mut x = 0;
		let mut y = 0;
		let mut max_y = i32::MIN;
		while velocity_x != 0 || y > target_area.y {
			x += velocity_x;
			y += velocity_y;
			max_y = std::cmp::max(y, max_y);
			if target_area.inside(x, y) {
				return LandPoint::Inside(max_y);
			}
			velocity_y -= 1;
			velocity_x -= velocity_x.signum();
		}
		if x <= target_area.x || y <= target_area.y {
			LandPoint::Under
		} else {
			LandPoint::Over
		}
	}

	fn find_max_y(velocity_x: i32, target_area: &TargetArea) -> i32 {
		let mut max_y = i32::MIN;
		let mut velocity_y = target_area.y;

		while {
			let keep_going = match emulate_launch(velocity_x, velocity_y, target_area) {
				LandPoint::Over => false,
				LandPoint::Under => true,
				LandPoint::Inside(y) => {
					max_y = std::cmp::max(max_y, y);
					true
				}
			};
			keep_going && velocity_y.abs() < (target_area.y.abs() + target_area.height)
		} {
			velocity_y += 1;
		}
		max_y
	}

	let min_x = ((-1.0 + (1.0 + 8.0 * (target_area.x as f32)).sqrt()) / 2.0).ceil() as i32;
	let max_x = target_area.x + target_area.width;

	let mut max_y = i32::MIN;
	for x in min_x..(max_x + 1) {
		let new_max_y = find_max_y(x, target_area);
		max_y = std::cmp::max(max_y, new_max_y);
	}
	println!("{}", aoc_utils::output::highlight(max_y));
}

fn part_2(target_area: &TargetArea) {
	fn emulate_launch(
		mut velocity_x: i32,
		mut velocity_y: i32,
		target_area: &TargetArea,
	) -> LandPoint {
		let mut x = 0;
		let mut y = 0;
		let mut max_y = i32::MIN;
		while velocity_x != 0 || y > target_area.y {
			x += velocity_x;
			y += velocity_y;
			max_y = std::cmp::max(y, max_y);
			if target_area.inside(x, y) {
				return LandPoint::Inside(max_y);
			}
			velocity_y -= 1;
			velocity_x -= velocity_x.signum();
		}
		if x <= target_area.x || y <= target_area.y {
			LandPoint::Under
		} else {
			LandPoint::Over
		}
	}

	fn find_sum(velocity_x: i32, target_area: &TargetArea) -> i32 {
		let mut sum = 0;
		let mut velocity_y = target_area.y;

		while {
			let keep_going = match emulate_launch(velocity_x, velocity_y, target_area) {
				LandPoint::Over => false,
				LandPoint::Under => true,
				LandPoint::Inside(_) => {
					sum += 1;
					true
				}
			};
			keep_going && velocity_y.abs() < (target_area.y.abs() + target_area.height)
		} {
			velocity_y += 1;
		}
		sum
	}

	let min_x = ((-1.0 + (1.0 + 8.0 * (target_area.x as f32)).sqrt()) / 2.0).ceil() as i32;
	let max_x = target_area.x + target_area.width;

	let mut sum = 0;
	for x in min_x..(max_x + 1) {
		sum += find_sum(x, target_area);
	}
	println!("count: {}", aoc_utils::output::highlight(sum));
}

fn main() -> aoc_utils::Result {
	let target_area = TargetArea::load()?;
	eprintln!("Target area: {}", aoc_utils::output::highlight_soft(format!("{:?}", target_area)));
	part_1(&target_area);
	part_2(&target_area);
	Ok(())
}
