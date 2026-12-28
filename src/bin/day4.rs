use std::io::BufRead;

use aoc2026::read_file_from_args;

fn is_equal((a, b): (&u8, &u8)) -> bool {
    *a == b'?' || *b == b'?' || *a == *b
}

fn slice_is_equals(a: &[u8], b: &[u8]) -> bool {
    println!(
        "Slice a: {} Slice b: {}",
        String::from_utf8_lossy(a),
        String::from_utf8_lossy(b)
    );
    a.iter().zip(b).all(is_equal)
}

struct Instruction<'a> {
    slice: &'a [u8],
    special_values: Vec<Option<u8>>,
}

impl<'a> Instruction<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            slice: input,
            special_values: input.iter().map(|_| Option::None).collect(),
        }
    }
}



impl Instruction<'_> {
    fn len(&self) -> usize {
        self.slice.len()
    }

    fn matches(&mut self, other: &[u8]) -> bool {
        println!("Instruction: {}, other: {}",
            String::from_utf8_lossy(self.slice),
            String::from_utf8_lossy(other)
        );

        for ((original, special), other) in self
            .slice
            .iter()
            .zip(self.special_values.iter_mut())
            .zip(other)
        {
            if *other == b'?' {
                continue;
            }

            if let Some(special) = special {
                if *special != *other {
                    return false;
                }
            } else {
                if *original == b'?' {
                    *special = Some(*other);
                } else {
                    if *original != *other {
                        return false;
                    }
                }
            }
        }

        return true;
    }
}

fn main() -> Result<(), String> {
    let file = read_file_from_args()?;

    let mut count = 0;

    'lines: for line in file.lines() {
        let line = line.map_err(|_| "Failed to read line".to_string())?;
        let bytes = line.as_bytes();

        for instruction_end_idx in 1..bytes.len() {
            let mut instruction = Instruction::new(&bytes[0..instruction_end_idx]);

            if (&bytes[instruction_end_idx..])
                .chunks(instruction.len())
                .all(|chunk| instruction.matches(chunk))
            {
                count += instruction.len();
                println!("Instruction is {} line is {line}", String::from_utf8_lossy(instruction.slice));
                continue 'lines;
            }
        }

        count += line.len();
    }

    println!("Count is {count}");

    Ok(())
}
