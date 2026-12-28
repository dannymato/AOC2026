#![feature(vec_from_fn)]

use std::io::BufRead;

use aoc2026::read_file_from_args;

fn build_password(init: &str, password_start: usize, password_length: usize) -> String {
    let mut buf = Vec::from_fn(password_start + password_length, |_| 0u8);

    for (buf_val, init_val) in buf.iter_mut().zip(init.as_bytes()) {
        *buf_val = *init_val;
    }

    for extension_length in 1.. {
        let input_start = summation(extension_length - 1) + init.len();
        println!(
            "Extension Length: {extension_length} Input Start: {input_start} String: {} Values: {:?}",
            String::from_utf8_lossy(&buf),
            &buf
        );

        if input_start > buf.len() {
            println!(
                "String from {:?}",
                &buf[password_start - 1..password_start + password_length - 1]
            );
            return String::from_utf8_lossy(
                &buf[password_start - 1..password_start - 1 + password_length],
            )
            .to_string();
        }

        let (reader, writer) = buf.split_at_mut(input_start);
        let reader_start = extension_length - 1;
        let reader_end = reader_start + extension_length;

        for (buf_val, copy_val) in writer
            .iter_mut()
            .zip(reader[reader_start..reader_end].iter().rev())
        {
            *buf_val = *copy_val;
        }
    }

    unreachable!();
}

fn summation(start: usize) -> usize {
    (start * (start + 1)) / 2
}


struct PasswordBuilder {
    initial: String,
    password_start: usize,
    password_length: usize,
}
//swnsfqwnmbfqwrwn
//
impl PasswordBuilder {
    fn build_password(&self) -> String {
        (0..self.password_length)
            .map(|i| self.find_value(i + self.password_start - 1) as char)
            .collect()
    }

    fn find_value(&self, index: usize) -> u8 {
        println!("Finding index {index}");
        if index < self.initial.len() {
            return self.initial.as_bytes()[index];
        }

        let (extension_number, extension_index) = self.find_extension_number(index);

        println!("Extensions {extension_number}, {extension_index}");

        let original_index = extension_number - 1 - extension_index;

        return self.find_value(extension_number - 1 + original_index);
    }

    fn find_extension_number(&self, index: usize) -> (usize, usize) {
        let mut end = self.initial.len();

        let mut extension_number = 1;
        loop {
            end += extension_number;
            if end > index {
                break;
            }

            extension_number += 1;
        }

        (extension_number, index - (end - extension_number))
    }
}

fn main() -> Result<(), String> {
    let file = read_file_from_args()?;

    let (seed, password_start, password_length) = parse_input(file)?;

    let password = build_password(&seed, password_start, password_length);

    println!("Password is {password}");
    let password_build = PasswordBuilder {
        initial: seed,
        password_start: password_start + 100000000000000,
        password_length,
    };

    println!("Password rec is {}", password_build.build_password());

    Ok(())
}

fn parse_input(file: impl BufRead) -> Result<(String, usize, usize), String> {
    let binding = file
        .lines()
        .map(|line| {
            line.map_err(|_| "Invalid".to_string())?
                .split(" ")
                .last()
                .ok_or_else(|| "Could not split".to_string())
                .map(|str| str.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;

    let binding = binding
        .as_array()
        .ok_or_else(|| "Input is not parsable".to_string())?;

    let [a, b, c] = binding;

    Ok((
        a.clone(),
        b.parse().map_err(|_| format!("Failed to parse {b}"))?,
        c.parse().map_err(|_| format!("Failed to parse {c}"))?,
    ))
}
