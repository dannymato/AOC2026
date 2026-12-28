use std::{collections::HashSet, io::BufRead};

use aoc2026::read_file_from_args;

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Swap(u32, u32),
    Octal,
    Backspace,
}

fn swap(mut input: u32, a: u32, b: u32) -> u32 {
    if input == 0 && a == 0 {
        return b;
    }

    let mut output = 0;
    let mut index = 0;
    while input != 0 {
        let last = input % 10;
        if last == a {
            output += b * 10u32.pow(index);
        } else {
            output += last * 10u32.pow(index);
        }

        index += 1;
        input /= 10;
    }

    output
}

#[test]
fn test_swap() {
    assert_eq!(swap(123, 2, 3), 133);
    assert_eq!(swap(0, 1, 3), 0);
    assert_eq!(swap(0, 0, 1), 1);
    assert_eq!(swap(101, 0, 8), 181);
}

fn octal(mut input: u32) -> u32 {
    let mut output = 0;
    let mut index = 0;
    while input != 0 {
        let last = input % 8;
        output += last * 10u32.pow(index);

        input /= 8;
        index += 1;
    }

    output
}

#[test]
fn test_octal() {
    assert_eq!(octal(123), 173);
    assert_eq!(octal(173), 255);
    assert_eq!(octal(9), 11);
}

fn convert_char_to_u32(byte: u8) -> u32 {
    (byte - b'0').into()
}

impl Action {
    fn parse(str: &str) -> Self {
        let bytes = str.as_bytes();
        if bytes.len() < 3 {
            panic!("Not enough bytes! {str}");
        }

        match bytes[1] {
            b'*' => Self::Multiply(convert_char_to_u32(bytes[2])),
            b'/' => Self::Divide(convert_char_to_u32(bytes[2])),
            b'o' => Self::Octal,
            b'b' => Self::Backspace,
            _ => match bytes[2] {
                b'-' => Self::Swap(convert_char_to_u32(bytes[1]), convert_char_to_u32(bytes[4])),
                _ => Self::Append(convert_char_to_u32(bytes[1])),
            },
        }
    }

    fn perform(&self, input: u32) -> u32 {
        match self {
            Self::Append(val) => input * 10 + val,
            Self::Multiply(val) => input * val,
            Self::Divide(val) => input / val,
            Self::Swap(a, b) => swap(input, *a, *b),
            Self::Octal => octal(input),
            Self::Backspace => input / 10,
        }
    }
}

#[test]
fn test_parse() {
    assert_eq!(Action::parse("[5]"), Action::Append(5));
    assert_eq!(Action::parse("[0->1]"), Action::Swap(0, 1));
    assert_eq!(Action::parse("[oct]"), Action::Octal);
    assert_eq!(Action::parse("[bksp]"), Action::Backspace);
    assert_eq!(Action::parse("[*1]"), Action::Multiply(1));
    assert_eq!(Action::parse("[/2]"), Action::Divide(2));
}

fn main() -> Result<(), String> {
    let mut file = read_file_from_args()?;

    let mut string = String::new();
    file.read_line(&mut string)
        .map_err(|_| "Failed to read line".to_string())?;

    let actions: Vec<_> = string.split(' ').map(Action::parse).collect();

    let mut values = HashSet::new();

    for action1 in &actions {
        for action2 in &actions {
            for action3 in &actions {
                values.insert(action3.perform(action2.perform(action1.perform(0))));
            }
        }
    }

    let total: u32 = values.iter().sum();

    println!("The sum of possible values is {total}");

    let all_total = find_values(&actions);

    println!("The sum of all possible values is {all_total}");

    Ok(())
}

fn find_values(actions: &[Action]) -> u32 {
    let mut values = HashSet::new();

    fn rec (input: u32, action: &Action, actions: &[Action], values: &mut HashSet<u32>) {
        let new_value = action.perform(input);

        if new_value > 9999 || new_value == 0 || values.contains(&new_value) {
            return
        }

        values.insert(new_value);

        return actions.iter().for_each(|action| rec(new_value, action, actions, values));
    }

    actions.iter().for_each(|action| {
        rec(0, action, actions, &mut values);
    });

    return values.iter().sum();
}
