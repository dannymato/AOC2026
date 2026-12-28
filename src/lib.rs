use std::{
    env::args,
    fs::File,
    io::{self, BufReader},
};

pub fn read_file_from_args() -> Result<impl io::BufRead, String> {
    let file_name = args().skip(1).next().ok_or("No file name passed".to_string())?;

    let file = File::open(&file_name).map_err(|_| format!("File name {} invalid", &file_name))?;

    return Ok(BufReader::new(file));
}

pub fn read_lines_into_ints(reader: impl io::BufRead) -> Result<Vec<u32>, String> {
    reader
        .lines()
        .map(|line| {
            let str = line.map_err(|_| "Failed to parse line".to_string())?;
            str.parse().map_err(|_| format!("Failed to parse {}", str))
        })
        .collect()
}
