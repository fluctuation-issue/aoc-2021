use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SnailNumber {
	left: Rc<RefCell<SnailNode>>,
	right: Rc<RefCell<SnailNode>>,
}

impl SnailNumber {
	fn new(left: SnailNodeContent, right: SnailNodeContent) -> Self {
		let left = SnailNode::new_with_is_left(left, true);
		let right = SnailNode::new_with_is_left(right, false);
		Self { left, right }
	}
}

impl std::ops::Add for SnailNumber {
	type Output = Rc<RefCell<SnailNode>>;
	fn add(self, other: Self) -> Self::Output {
		let result = SnailNumber::new(
			SnailNodeContent::SnailNumber(self),
			SnailNodeContent::SnailNumber(other),
		);
		SnailNode::from_snail_number(result, true)
	}
}

#[derive(Debug)]
pub struct SnailNode {
	content: SnailNodeContent,
	parent: Weak<RefCell<SnailNode>>,
	is_left: bool,
}

impl std::ops::Add<SnailNumber> for Rc<RefCell<SnailNode>> {
	type Output = Self;
	fn add(self, other: SnailNumber) -> Self::Output {
		self.borrow_mut().is_left = true;
		let result = SnailNumber {
			left: self,
			right: SnailNode::new_with_is_left(SnailNodeContent::SnailNumber(other), false),
		};
		SnailNode::from_snail_number(result, true)
	}
}

impl SnailNode {
	pub fn magnitude(&self) -> u32 {
		match &self.content {
			SnailNodeContent::Number(n) => *n,
			SnailNodeContent::SnailNumber(number) => {
				3 * number.left.borrow().magnitude() + 2 * number.right.borrow().magnitude()
			}
		}
	}

	fn new_with_is_left(content: SnailNodeContent, is_left: bool) -> Rc<RefCell<Self>> {
		match content {
			SnailNodeContent::SnailNumber(number) => Self::from_snail_number(number, is_left),
			SnailNodeContent::Number(number) => Rc::new(RefCell::new(Self {
				content: SnailNodeContent::Number(number),
				parent: Weak::new(),
				is_left,
			})),
		}
	}

	fn from_snail_number(snail_number: SnailNumber, is_left: bool) -> Rc<RefCell<Self>> {
		let result = Self {
			content: SnailNodeContent::SnailNumber(snail_number),
			parent: Weak::new(),
			is_left,
		};
		let parent = Rc::new(RefCell::new(result));
		match &parent.borrow().content {
			SnailNodeContent::SnailNumber(number) => {
				number.left.borrow_mut().parent = Rc::downgrade(&parent);
				number.right.borrow_mut().parent = Rc::downgrade(&parent);
				number.reduce();
			}
			_ => unreachable!("content IS snail number"),
		}
		parent
	}

	fn replace_with_snail_number(node: &Rc<RefCell<SnailNode>>, snail_number: SnailNumber) {
		let new_content = Self {
			content: SnailNodeContent::SnailNumber(snail_number),
			parent: Weak::clone(&node.borrow().parent),
			is_left: node.borrow().is_left,
		};
		node.replace(new_content);
		match &node.borrow().content {
			SnailNodeContent::SnailNumber(number) => {
				number.left.borrow_mut().parent = Rc::downgrade(node);
				number.right.borrow_mut().parent = Rc::downgrade(node);
			}
			_ => unreachable!("content IS snail number"),
		}
	}
}

impl std::cmp::PartialEq for SnailNode {
	fn eq(&self, other: &Self) -> bool {
		self.content == other.content
	}
}
impl Eq for SnailNode {}

#[derive(Debug, Clone, Eq, PartialEq)]
enum SnailNodeContent {
	SnailNumber(SnailNumber),
	Number(u32),
}

impl std::fmt::Display for SnailNumber {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "[{},{}]", self.left.borrow(), self.right.borrow())
	}
}

impl std::fmt::Display for SnailNode {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match &self.content {
			SnailNodeContent::Number(n) => write!(f, "{}", n),
			SnailNodeContent::SnailNumber(n) => write!(f, "{}", n),
		}
	}
}

impl std::str::FromStr for SnailNodeContent {
	type Err = std::string::ParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		match text.chars().next() {
			None => panic!("no text to parse"),
			Some(character) => match character {
				'[' => {
					let end = closing_bracket(text).expect("no matching closing ']'");
					let snail_number = SnailNumber::from_str(&text[0..end + 1]).expect("");
					Ok(Self::SnailNumber(snail_number))
				}
				_ => Ok(Self::Number(
					text.parse::<u32>().expect("must be an integer"),
				)),
			},
		}
	}
}

impl std::str::FromStr for SnailNumber {
	type Err = std::string::ParseError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		match text.chars().next() {
			None => panic!("no text to parse"),
			Some(character) => match character {
				'[' => {
					let end = closing_bracket(text).expect("no matching closing ']'");
					let mut bracket_counter = 0;
					let mut comma_position = Option::<usize>::None;
					for (i, character) in text[1..end].chars().enumerate() {
						match character {
							'[' => bracket_counter += 1,
							']' => bracket_counter -= 1,
							',' => {
								if bracket_counter == 0 {
									comma_position = Some(i + 1);
									break;
								}
							}
							_ => (),
						}
					}
					let comma_position = comma_position.expect("can not found comma");
					let left =
						SnailNodeContent::from_str(&text[1..comma_position]).expect("left snail");
					let right = SnailNodeContent::from_str(&text[comma_position + 1..end])
						.expect("right snail");
					Ok(Self::new(left, right))
				}
				_ => panic!("must be a pair"),
			},
		}
	}
}

fn closing_bracket(text: &str) -> Option<usize> {
	let mut counter = 0;
	for (i, character) in text.chars().enumerate() {
		match character {
			'[' => counter += 1,
			']' => {
				counter -= 1;
				if counter == 0 {
					return Some(i);
				}
			}
			_ => (),
		}
	}
	None
}

impl SnailNumber {
	fn reduce(&self) {
		let mut is_reduced = false;
		while !is_reduced {
			is_reduced = !explode(&self.left, 1)
				&& !explode(&self.right, 1)
				&& !split(&self.left)
				&& !split(&self.right);
		}
	}
}

fn explode(node: &Rc<RefCell<SnailNode>>, depth: u32) -> bool {
	let mut new_node = Option::None;
	let result = match &node.borrow().content {
		SnailNodeContent::Number(_) => false,
		SnailNodeContent::SnailNumber(number) => {
			if depth > 3 {
				if let (SnailNodeContent::Number(left), SnailNodeContent::Number(right)) = (
					&number.left.borrow().content,
					&number.right.borrow().content,
				) {
					new_node = Some(SnailNode {
						content: SnailNodeContent::Number(0),
						parent: Weak::clone(&node.borrow().parent),
						is_left: node.borrow().is_left,
					});
					let parent = node
						.borrow()
						.parent
						.upgrade()
						.expect("parent node can not be empty");

					if node.borrow().is_left {
						// If the current snail number is left, then its parent right child
						// must be updated.
						match parent.borrow().content {
							SnailNodeContent::SnailNumber(ref parent_number) => {
								update_leftmost_number(parent_number.right.clone(), |n| n + right);
							}
							_ => unreachable!("parent content must be a pair"),
						}
						// Find the parent of the first element that is a right one. And then, take its parent.
						if let Some(parent) =
							find_first_parent_node(Some(parent), |element| !element.is_left)
								.and_then(|right_parent| right_parent.borrow().parent.upgrade())
						{
							match parent.borrow().content {
								SnailNodeContent::SnailNumber(ref parent_number) => {
									update_rightmost_number(parent_number.left.clone(), |n| {
										n + left
									});
								}
								_ => unreachable!("parent content must be a pair"),
							}
						}
					} else {
						match parent.borrow().content {
							SnailNodeContent::SnailNumber(ref parent_number) => {
								update_rightmost_number(parent_number.left.clone(), |n| n + left);
							}
							_ => unreachable!("parent content must be a pair"),
						}
						if let Some(parent) =
							find_first_parent_node(Some(parent), |element| element.is_left)
								.and_then(|left_parent| left_parent.borrow().parent.upgrade())
						{
							match parent.borrow().content {
								SnailNodeContent::SnailNumber(ref parent_number) => {
									update_leftmost_number(parent_number.right.clone(), |n| {
										n + right
									});
								}
								_ => unreachable!("parent content must be a pair"),
							}
						}
					}
				}
				true
			} else {
				explode(&number.left, depth + 1) || explode(&number.right, depth + 1)
			}
		}
	};
	if let Some(new_node) = new_node {
		*node.borrow_mut() = new_node;
	}
	result
}

fn find_first_parent_node<P: Fn(&SnailNode) -> bool>(
	mut element: Option<Rc<RefCell<SnailNode>>>,
	predicate: P,
) -> Option<Rc<RefCell<SnailNode>>> {
	while element.is_some() && !predicate(&element.as_ref().unwrap().borrow()) {
		element = element.unwrap().borrow().parent.upgrade();
	}
	element
}

fn update_rightmost_number<F: Fn(u32) -> u32>(node: Rc<RefCell<SnailNode>>, function: F) {
	let new_number = match &node.borrow().content {
		SnailNodeContent::Number(number) => Some(SnailNodeContent::Number(function(*number))),
		SnailNodeContent::SnailNumber(number) => {
			update_rightmost_number(number.right.clone(), function);
			None
		}
	};
	if let Some(new_number) = new_number {
		node.borrow_mut().content = new_number;
	}
}

fn update_leftmost_number<F: Fn(u32) -> u32>(node: Rc<RefCell<SnailNode>>, function: F) {
	let new_number = match &node.borrow().content {
		SnailNodeContent::Number(number) => Some(SnailNodeContent::Number(function(*number))),
		SnailNodeContent::SnailNumber(number) => {
			update_leftmost_number(number.left.clone(), function);
			None
		}
	};
	if let Some(new_number) = new_number {
		node.borrow_mut().content = new_number;
	}
}

fn split(node: &Rc<RefCell<SnailNode>>) -> bool {
	let mut new_snail_number = Option::None;
	let result = match &node.borrow().content {
		SnailNodeContent::Number(n) => {
			if *n > 9 {
				let half = *n as f32 / 2.0;
				let left = SnailNodeContent::Number(half.floor() as u32);
				let right = SnailNodeContent::Number(half.ceil() as u32);
				new_snail_number = Some(SnailNumber::new(left, right));
				true
			} else {
				false
			}
		}
		SnailNodeContent::SnailNumber(number) => split(&number.left) || split(&number.right),
	};
	if let Some(new_snail_number) = new_snail_number {
		SnailNode::replace_with_snail_number(node, new_snail_number);
	}
	result
}
