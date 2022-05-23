struct Bits {
	bytes: Vec<u8>,
	position: usize,
	limit: usize,
}

impl Bits {
	fn new(bytes: Vec<u8>) -> Self {
		let limit = bytes.len() * 8;
		Self::new_with_limit(bytes, limit)
	}

	fn new_with_limit(bytes: Vec<u8>, limit: usize) -> Self {
		Self {
			bytes,
			position: 0,
			limit,
		}
	}

	fn read(&mut self, bits: usize) -> Option<Vec<u8>> {
		if self.ended() {
			return None;
		}
		let max_bits = std::cmp::min(self.limit - self.position, bits);

		let output_bytes_count = max_bits / 8 + if (max_bits % 8) > 0 { 1 } else { 0 };
		let mut byte_position = self.position / 8;
		let mut bit_position = self.position % 8;
		let mut read_bits_count = 0;
		let mut result = Vec::new();
		result.resize(output_bytes_count, 0);
		let mut output_bit_position = 0;
		let mut output_byte_position = 0;
		while read_bits_count < max_bits {
			let to_read = std::cmp::min(
				std::cmp::min(8 - output_bit_position, 8 - bit_position),
				max_bits - read_bits_count,
			);
			let read = (self.bytes[byte_position] >> (8 - bit_position - to_read))
				& ((1 << to_read as u16) - 1) as u8;
			result[output_byte_position] |= read << (8 - output_bit_position - to_read);
			if to_read + output_bit_position > 7 {
				output_byte_position += 1;
			}
			output_bit_position = (output_bit_position + to_read) % 8;
			if to_read + bit_position > 7 {
				byte_position += 1;
			}
			bit_position = (bit_position + to_read) % 8;
			read_bits_count += to_read;
		}
		self.position += max_bits;
		Some(result)
	}

	fn ended(&self) -> bool {
		self.position + 1 > self.limit
	}

	fn is_last_byte(&self) -> bool {
		(self.position / 8) + 2 > self.bytes.len()
	}
}

#[derive(Debug)]
struct Packet {
	version: u8,
	id: u8,
	content: PacketContent,
}

#[derive(Debug)]
enum PacketContent {
	LiteralValue(Vec<u8>),
	Packets(Vec<Packet>),
}

impl Packet {
	fn evaluate(&self) -> u64 {
		let packets = match &self.content {
			PacketContent::LiteralValue(value) => {
				return value
					.iter()
					.fold(0, |acc, current| acc << 8 | *current as u64)
			}
			PacketContent::Packets(packets) => packets,
		};
		/*
			Packets with type ID 0 are sum packets - their value is the sum of the values of their sub-packets. If they only have a single sub-packet, their value is the value of the sub-packet.
			Packets with type ID 1 are product packets - their value is the result of multiplying together the values of their sub-packets. If they only have a single sub-packet, their value is the value of the sub-packet.
			Packets with type ID 2 are minimum packets - their value is the minimum of the values of their sub-packets.
			Packets with type ID 3 are maximum packets - their value is the maximum of the values of their sub-packets.
			Packets with type ID 5 are greater than packets - their value is 1 if the value of the first sub-packet is greater than the value of the second sub-packet; otherwise, their value is 0. These packets always have exactly two sub-packets.
			Packets with type ID 6 are less than packets - their value is 1 if the value of the first sub-packet is less than the value of the second sub-packet; otherwise, their value is 0. These packets always have exactly two sub-packets.
			Packets with type ID 7 are equal to packets - their value is 1 if the value of the first sub-packet is equal to the value of the second sub-packet; otherwise, their value is 0. These packets always have exactly two sub-packets.
		*/
		match self.id {
			0 => packets
				.iter()
				.fold(0, |acc, current| acc + current.evaluate()),
			1 => packets
				.iter()
				.fold(1, |acc, current| acc * current.evaluate()),
			2 => packets.iter().fold(u64::MAX, |acc, current| {
				std::cmp::min(acc, current.evaluate())
			}),
			3 => packets
				.iter()
				.fold(0, |acc, current| std::cmp::max(acc, current.evaluate())),
			id => {
				assert_eq!(
					packets.len(),
					2,
					"packet >, < and == must have exactly 2 subpackets"
				);
				match id {
					5 => {
						if packets[0].evaluate() > packets[1].evaluate() {
							1
						} else {
							0
						}
					}
					6 => {
						if packets[0].evaluate() < packets[1].evaluate() {
							1
						} else {
							0
						}
					}
					7 => {
						if packets[0].evaluate() == packets[1].evaluate() {
							1
						} else {
							0
						}
					}
					_ => panic!("unknown packet id {}", id),
				}
			}
		}
	}
}

fn parse_literal_packet_content(bits: &mut Bits) -> Vec<u8> {
	let mut literal = vec![];
	let mut counter = 0;
	let mut current = bits.read(5).expect("literal packet")[0];
	let mut keep_going = true;
	while keep_going {
		if counter % 2 == 0 {
			literal.push(((current >> 3) & 0x0F) << 4);
		} else {
			let last_index = literal.len() - 1;
			literal[last_index] |= (current >> 3) & 0x0F;
		}
		counter += 1;
		if (current >> 7) & 1 == 0 {
			keep_going = false;
		} else {
			current = bits.read(5).expect("literal packet")[0];
		}
	}
	// if is odd, then shift by one
	if counter % 2 == 1 {
		let mut previous_low = 0;
		for literal_byte in literal.iter_mut() {
			let high = *literal_byte >> 4;
			let low = *literal_byte & 0x0F;

			*literal_byte = (previous_low << 4) | high;
			previous_low = low;
		}
	}
	literal
}

fn parse_operator_packet_content(bits: &mut Bits) -> Vec<Packet> {
	let length_type_id = bits.read(1).expect("operator packet: length type id")[0] >> 7;
	// length of the sub packets
	if length_type_id == 0 {
		let inner_subpacket_bits_count = bits.read(15).expect("inner subpatcket bits length");
		let inner_subpacket_bits_count: u16 = (((inner_subpacket_bits_count[0] >> 1) as u16) << 8)
			| (((inner_subpacket_bits_count[0] & 1) as u16) << 7)
			| (inner_subpacket_bits_count[1] >> 1) as u16;

		let inner_bytes = bits
			.read(inner_subpacket_bits_count as usize)
			.expect("get inner bits");
		let inner_bits = Bits::new_with_limit(inner_bytes, inner_subpacket_bits_count as usize);
		parse_packets(inner_bits)
	}
	// number of subpackets
	else {
		let subpackets_count = bits.read(11).expect("number of subpatckets");
		let subpackets_count: u16 =
			(subpackets_count[0] >> 5) as u16 | ((subpackets_count[1] >> 5) as u16);
		let mut subpackets = Vec::with_capacity(subpackets_count as usize);

		for _ in 0..subpackets_count {
			subpackets.push(parse_packet(bits).expect("need subpacket"));
		}
		subpackets
	}
}

fn parse_packet(bits: &mut Bits) -> Option<Packet> {
	let standard_header = bits.read(6).expect("standard header")[0] >> 2;
	let version = standard_header >> 3;
	let id = standard_header & 0b00000111;
	let content;
	// literal packet
	if id == 4 {
		let literal = parse_literal_packet_content(bits);
		content = PacketContent::LiteralValue(literal);
	}
	// operator packet
	else {
		let inner_packets = parse_operator_packet_content(bits);
		content = PacketContent::Packets(inner_packets);
	}

	let packet = Packet {
		version,
		id,
		content,
	};
	Some(packet)
}

fn parse_packets(mut bits: Bits) -> Vec<Packet> {
	let mut result = Vec::new();
	while !bits.is_last_byte() {
		match parse_packet(&mut bits) {
			Some(packet) => result.push(packet),
			None => break,
		}
	}
	result
}

fn parse_hex_packets(hex: &str) -> Vec<Packet> {
	let bytes = hex
		.chars()
		.map(|byte| byte.to_digit(16).expect("must be an hexadecimal character"))
		.collect::<Vec<_>>();
	let bytes = bytes[..]
		.chunks(2)
		.map(|chunk| ((chunk[0] << 4) + chunk[1]) as u8)
		.collect::<Vec<u8>>();
	let bits = Bits::new(bytes);
	parse_packets(bits)
}

fn version_sum(packet: &Packet) -> u32 {
	packet.version as u32
		+ match &packet.content {
			PacketContent::LiteralValue(_) => 0,
			PacketContent::Packets(packets) => packets
				.iter()
				.fold(0, |acc, current| acc + version_sum(current)),
		}
}

fn part_1(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<(String, Vec<Packet>)>> {
	let mut result_packets = Vec::new();
	println!("=====\nPART 1");
	for line in lines {
		let line = line?;
		let packets = parse_hex_packets(&line);
		let version_sum = packets
			.iter()
			.fold(0, |acc, current| acc + version_sum(current));
		println!(
			"packet `{}` has a version sum: {}",
			line,
			aoc_utils::output::highlight(version_sum)
		);

		result_packets.push((line, packets));
	}
	println!();
	Ok(result_packets)
}

fn part_2(packets_list: Vec<(String, Vec<Packet>)>) {
	println!("=====\nPART 2");
	for (line, packets) in packets_list {
		let result = packets
			.iter()
			.fold(0, |acc, current| acc + current.evaluate());
		println!("{}: {}", line, aoc_utils::output::highlight(result));
	}
}

fn main() -> aoc_utils::Result {
	let packets_list = part_1(aoc_utils::input::read_lines()?)?;
	part_2(packets_list);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::Bits;

	#[test]
	fn test_bits_read_bytes() {
		let bytes = vec![0b01010101, 0b11101110];
		let mut bits = Bits::new(bytes);
		assert_eq!(bits.read(8), Some(vec![0b01010101]));
		assert_eq!(bits.read(8), Some(vec![0b11101110]));
		assert_eq!(bits.read(1), None);
	}

	#[test]
	fn test_bits_read_half_bytes() {
		let bytes = vec![0b01010101, 0b11101110];
		let mut bits = Bits::new(bytes);
		assert_eq!(bits.read(4), Some(vec![0b01010000]));
		assert_eq!(bits.read(4), Some(vec![0b01010000]));
		assert_eq!(bits.read(4), Some(vec![0b11100000]));
		assert_eq!(bits.read(4), Some(vec![0b11100000]));
	}

	#[test]
	fn test_bits_read_several_bytes() {
		let bytes = vec![0b01010101, 0b11101110];
		let mut bits = Bits::new(bytes);
		// 01010101 11101110
		// AAABBBBB BBBBBBBB
		//    10101 11101110
		//    10101111 01110---
		assert_eq!(bits.read(3), Some(vec![0b01000000]));
		assert_eq!(bits.read(13), Some(vec![0b10101111, 0b01110000]));

		let bytes = vec![0b01010101, 0b11101110, 0b01100110];
		let mut bits = Bits::new(bytes);
		assert_eq!(bits.read(3), Some(vec![0b01000000]));
		assert_eq!(bits.read(16), Some(vec![0b10101111, 0b01110011]));
		assert_eq!(bits.read(3), Some(vec![0b00100000]));
		assert_eq!(bits.read(2), Some(vec![0b10000000]));
	}
}
