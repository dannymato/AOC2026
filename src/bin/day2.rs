use core::fmt;
use std::io::Read;

use aoc2026::read_file_from_args;

#[derive(Debug, Ord, PartialEq, Eq)]
struct Instruction(u32);

impl PartialOrd for Instruction {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.0 == other.0 {
            return Some(std::cmp::Ordering::Equal);
        }
        if self.0 == 0 {
            return Some(std::cmp::Ordering::Less);
        }
        if other.0 == 0 {
            return Some(std::cmp::Ordering::Greater);
        }

        (5 - self.0).partial_cmp(&(5 - other.0))
    }
}

impl TryFrom<u8> for Instruction {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Instruction(0)),
            b'o' => Ok(Instruction(1)),
            b'y' => Ok(Instruction(2)),
            b'g' => Ok(Instruction(3)),
            b'b' => Ok(Instruction(4)),
            b'v' => Ok(Instruction(5)),
            b'\n' => Ok(Instruction(15)),
            _ => Err(format!("Invalid byte {}", value as char)),
        }
    }
}

fn main() -> Result<(), String> {
    let file = read_file_from_args()?;

    let mut instructions: Vec<Instruction> = file
        .bytes()
        .map(|b| Instruction::try_from(b.map_err(|_| "Unknown error".to_string())?))
        .collect::<Result<Vec<Instruction>, String>>()?;

    instructions.pop();

    instructions.sort();

    println!("Sorted insts {instructions:?}");

    let mut cur_pos = 0;
    let mut tot_distance = 0;

    for inst in instructions {
        let new_pos = inst.0;
        if new_pos == 15 {
            continue;
        }

        let distance = if new_pos > cur_pos {
            new_pos - cur_pos
        } else {
            6 - cur_pos + new_pos
        };

        tot_distance += distance;

        cur_pos = new_pos;
    }

    println!("Total distance {tot_distance}");

    Ok(())
}
