use std::collections::{HashMap,HashSet};

use aoc_input;

struct Segment {
	name: String,
	outcomes: Vec<String>,
	is_small_cave: bool,
}

impl std::fmt::Display for Segment {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "\x1b[{}m{}\x1b[0m -> {:?}", if self.is_small_cave { 31 } else { 32 }, self.name, self.outcomes)
	}
}

fn push_segment(into: &mut HashMap<String, Segment>, from: &String, to: &String) {
	match into.get_mut(from) {
		Some(from) => (*from).outcomes.push(String::from(to)),
		None => { into.insert(String::from(from), Segment { name: String::from(from), outcomes: vec![String::from(to)], is_small_cave: &from.to_lowercase() == from }); },
	}
}

fn load_segments() -> Result<HashMap<String, Segment>, Box<dyn std::error::Error>> {
	let lines = aoc_input::read_input_lines()?;
	let mut segments = HashMap::<String, Segment>::new();
	for line in lines {
		let line = line?;
		let mut words = line.split("-");
		let cave_a = String::from(words.next().unwrap());
		let cave_b = String::from(words.next().unwrap());

		push_segment(&mut segments, &cave_a, &cave_b);
		push_segment(&mut segments, &cave_b, &cave_a);
	}
	Ok(segments)
}

struct Walker<'a>
{
	segments: &'a HashMap<String, Segment>,
	paths: Vec<Vec<String>>,
}

impl<'a> Walker<'a> {
	fn new(segments: &'a HashMap<String, Segment>) -> Self {
		Self { segments, paths: vec![] }
	}

	/// Search through all paths.
	fn walk(&mut self) {
		fn _walk(walker: &mut Walker, visited: HashSet<&str>, current_path: Vec<&str>, new_segment_name: &str) {
			let mut new_path = current_path.into_iter().collect::<Vec<&str>>();
			new_path.push(new_segment_name);
			if new_segment_name == "end" {
				walker.paths.push(new_path.into_iter().map(String::from).collect());
			} else {
				let mut new_visited = visited.clone();
				let new_segment = walker.segments.get(new_segment_name).unwrap();
				if new_segment.is_small_cave {
					new_visited.insert(new_segment_name);
				}
				for child in new_segment.outcomes.iter().filter(|name| !new_visited.contains(name.as_str())) {
					_walk(walker, new_visited.clone(), new_path.clone(), child);
				}
			}
		}
		_walk(self, HashSet::new(), vec![], "start");
	}

	/// Search through all paths, but one can go twice in small caves.
	fn walk_twice(&mut self) {
		fn _walk(walker: &mut Walker, visited: HashSet<&str>, single_cave_visited: bool, current_path: Vec<&str>, new_segment_name: &str) {
			let mut new_path = current_path.into_iter().collect::<Vec<&str>>();
			new_path.push(new_segment_name);
			if new_segment_name == "end" {
				walker.paths.push(new_path.into_iter().map(String::from).collect());
			} else {
				let mut new_visited = visited.clone();
				let new_segment = walker.segments.get(new_segment_name).unwrap();
				if new_segment.is_small_cave {
					new_visited.insert(new_segment_name);
				}
				for child in new_segment.outcomes.iter() {
					if !new_visited.contains(&child.as_str()) {
						_walk(walker, new_visited.clone(), single_cave_visited, new_path.clone(), child);
					} else if !single_cave_visited && child != "start" {
						_walk(walker, new_visited.clone(), true, new_path.clone(), child);
					}
				}
			}
		}
		_walk(self, HashSet::new(), false, vec![], "start");
	}
}

fn part_1(segments: &HashMap<String, Segment>) -> aoc_input::Result {
	for segment in segments.values() {
		println!("{}", segment);
	}
	let mut walker = Walker::new(segments);
	walker.walk();
	println!("Number of paths: {}", walker.paths.len());
	Ok(())
}

fn part_2(segments: &HashMap<String, Segment>) -> aoc_input::Result {
	for segment in segments.values() {
		println!("{}", segment);
	}
	let mut walker = Walker::new(segments);
	walker.walk_twice();

	walker.paths.sort();
	for path in &walker.paths {
		println!("{:?}", path);
	}
	println!("Number of paths: {}", walker.paths.len());
	Ok(())
}

fn main() -> aoc_input::Result {
	let segments = load_segments()?;
	part_1(&segments)?;
	part_2(&segments)
}
