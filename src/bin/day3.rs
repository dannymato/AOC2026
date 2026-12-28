use std::{
    collections::HashSet, io::BufRead, ops::{Add, Sub},
};

use aoc2026::read_file_from_args;

struct Grid {
    values: Vec<u8>,
    width: usize,
    height: usize,
    trees: Vec<Vector>,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
struct Vector {
    x: i32,
    y: i32,
}

impl Vector {
    fn rotate90(&self) -> (Vector, Vector) {
        (
            Vector {
                x: -self.y,
                y: self.x,
            },
            Vector {
                x: self.y,
                y: -self.x,
            },
        )
    }

    fn rotate180(&self) -> Vector {
        Vector {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        Vector {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vector {
    type Output = Vector;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Grid {
    fn try_new(reader: impl BufRead) -> Result<Self, String> {
        let mut values = Vec::new();
        let mut lines = reader.lines();
        let line_error = |_| "Failed to read line".to_string();
        let first_line = lines
            .next()
            .ok_or("Empty file".to_string())?
            .map_err(line_error)?;

        let mut height = 0;
        let mut trees = Vec::new();

        let mut push_line = |line: String| {
            let bytes = line.as_bytes();
            values.extend_from_slice(bytes);

            for (i, byte) in bytes.iter().enumerate() {
                if *byte == b'#' {
                    trees.push(Vector {
                        x: i as i32,
                        y: height as i32,
                    });
                }
            }

            height += 1;
        };

        let width = first_line.len();
        push_line(first_line);

        for line in lines {
            push_line(line.map_err(line_error)?);
        }

        Ok(Self {
            values,
            width,
            height,
            trees,
        })
    }

    fn count_squares(&self) -> u32 {
        let mut square_count = 0;
        for row in 0..self.height {
            for left_col in 0..self.width {
                if self.values[row * self.width + left_col] != b'#' {
                    continue;
                }

                for right_col in (left_col + 1)..self.width {
                    if self.is_square(left_col, right_col, row) {
                        square_count += 1;
                    }
                }
            }
        }

        square_count
    }

    fn count_squares_with_rotation(&self) -> u32 {
        let mut square_count = 0;
        let mut hash_set = HashSet::new();

        for (i, tree) in self.trees[..self.trees.len() - 1].iter().enumerate() {
            for other_tree in &self.trees[i + 1..] {
                let between = *other_tree - *tree;

                let (rot_vec1, rot_vec2) = between.rotate90();

                let cand_a = rot_vec1 + *other_tree;

                if self.is_tree(&cand_a) {
                    let reverse_between = between.rotate180();

                    let last_point = reverse_between + cand_a;

                    if self.is_tree(&last_point) {
                        hash_set.insert((*tree, *other_tree, cand_a, last_point));
                        square_count += 1;
                    }
                }

                //let cand_b = rot_vec2 + *other_tree;

                //if self.is_tree(&cand_b) {
                //    let reverse_between = between.reverse();

                //    let last_point = reverse_between + cand_b;

                //    if self.is_tree(&last_point) {
                //        hash_set.insert((*tree, *other_tree, cand_b, last_point));
                //        square_count += 1;
                //    }
                //}
            }
        }

        println!("Hash set size {}", hash_set.len());

        square_count
    }

    fn is_tree(&self, point: &Vector) -> bool {
        if point.x < 0
            || point.y < 0
            || point.x as usize >= self.width
            || point.y as usize >= self.height
        {
            return false;
        }

        self.values[point.y as usize * self.width + point.x as usize] == b'#'
    }

    fn is_square(&self, left_bound: usize, right_bound: usize, starting_row: usize) -> bool {
        if self.values[self.width * starting_row + left_bound] == b'#'
            && self.values[self.width * starting_row + right_bound] == b'#'
        {
            let square_size = right_bound - left_bound;
            if square_size + starting_row < self.height
                && self.values[((square_size + starting_row) * self.width) + left_bound] == b'#'
                && self.values[((square_size + starting_row) * self.width) + right_bound] == b'#'
            {
                return true;
            }
        }

        false
    }
}

fn main() -> Result<(), String> {
    let file = read_file_from_args()?;

    let grid = Grid::try_new(file)?;

    let squares = grid.count_squares();

    println!("Found {squares} squares");

    let rotated_squares = grid.count_squares_with_rotation();

    println!("Found {rotated_squares} with rotation");

    Ok(())
}
