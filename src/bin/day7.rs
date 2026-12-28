#![feature(map_try_insert)]
use std::{borrow::Cow, collections::HashMap, io::BufRead};

use aoc2026::read_file_from_args;
use z3::{
    Solver, ast::{Ast, Int, Real},
};

enum PositionIndicator {
    Absolute(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

struct Node {
    id: String,
    position_indicator: PositionIndicator,
}

fn parse_coords(str: &str) -> (i32, i32) {
    let mut tokens = str.split(",");

    let e = |e| format!("Failed to parse {str}, {e}");
    let x = tokens.next().unwrap();

    println!("Parsing from x {x}");
    let y = tokens.next().unwrap();

    println!("parsing from y {y}");

    (x.parse().map_err(e).unwrap(), y.parse().map_err(e).unwrap())
}

impl Node {
    fn parse(string: String) -> Self {
        let mut tokens = string.split(" ");

        let id = tokens.next().unwrap();
        let mut tokens = tokens.skip(1);
        let token = tokens.next().unwrap();
        println!("Parsing with token {token}");

        let pos = match token {
            "at" => {
                println!("Parsing absolute");
                let (x, y) = parse_coords(tokens.next().unwrap());
                PositionIndicator::Absolute(x, y)
            }
            "between" => PositionIndicator::Between(
                tokens.next().unwrap().to_string(),
                tokens.skip(1).next().unwrap().to_string(),
            ),
            _ => {
                // Relative
                let (x, y) = parse_coords(token);
                println!("Got relative coords {x}, {y}");
                PositionIndicator::Relative(tokens.skip(1).next().unwrap().to_string(), x, y)
            }
        };

        Self {
            id: id.to_string(),
            position_indicator: pos,
        }
    }
}

fn main() -> Result<(), String> {
    let file = read_file_from_args()?;

    let nodes: Vec<_> = file
        .lines()
        .map(Result::unwrap)
        .map(Node::parse)
        .collect();

    println!("Nodes count {}", nodes.len());

    find_x(nodes.iter());

    Ok(())
}

fn find_position(node: &Node, nodes: &HashMap<String, Node>) -> (i32, i32) {
    match &node.position_indicator {
        PositionIndicator::Absolute(x, y) => (*x, *y),
        PositionIndicator::Relative(other, x, y) => {
            let other = nodes
                .get(other)
                .expect(&format!("From node {}. Unknown node {other}", node.id));
            let (other_x, other_y) = find_position(other, nodes);
            (x + other_x, y + other_y)
        }
        PositionIndicator::Between(a, b) => {
            let node_a = nodes.get(a).unwrap();
            let (xa, ya) = find_position(node_a, nodes);

            let node_b = nodes.get(b).unwrap();
            let (xb, yb) = find_position(node_b, nodes);
            ((xa + xb) / 2, (ya + yb) / 2)
        }
    }
}

fn find_x<'a>(nodes: impl Iterator<Item = &'a Node> + Clone) {
    let mut consts: HashMap<_, _> = HashMap::new();

    for node in nodes.clone() {
        let _ = consts.try_insert(
            Cow::Borrowed(&node.id),
            (
                Real::fresh_const(&format!("{}_x", node.id)),
                Real::fresh_const(&format!("{}_y", node.id)),
            ),
        );

        match node.position_indicator {
            PositionIndicator::Relative(ref other, _, _) => {
                let _ = consts.try_insert(
                    Cow::Borrowed(other),
                    (
                        Real::fresh_const(&format!("{}_x", other)),
                        Real::fresh_const(&format!("{}_y", other)),
                    ),
                );
            }
            PositionIndicator::Between(ref a, ref b) => {
                let _  = consts.try_insert(
                    Cow::Borrowed(a),
                    (
                        Real::fresh_const(&format!("{}_x", a)),
                        Real::fresh_const(&format!("{}_y", a)),
                    ),
                );

                let _ = consts.try_insert(
                    Cow::Borrowed(b),
                    (
                        Real::fresh_const(&format!("{}_x", b)),
                        Real::fresh_const(&format!("{}_y", b)),
                    ),
                );
            }
            _ => {}
        }
    }

    let mut keys = consts.keys().collect::<Vec<_>>();
    keys.sort();

    println!("All nodes: {:?}", keys);

    let solver = Solver::new();

    for node in nodes {
        if node.id == "X" {
            println!("Processing node X");
        }
        let (x_const, y_const) = consts.get(&node.id).expect("Invalid");

        match node.position_indicator {
            PositionIndicator::Absolute(x, y) => {
                solver.assert(x_const.eq(Real::from_rational(x.into(), 1)));
                solver.assert(y_const.eq(Real::from_rational(y.into(), 1)));
            }
            PositionIndicator::Relative(ref other_id, x, y) => {
                let (other_x, other_y) = consts.get(other_id).expect("Invalid");

                solver.assert(x_const.eq(other_x + Real::from_rational(x.into(), 1)));
                solver.assert(y_const.eq(other_y + Real::from_rational(y.into(), 1)));
            }
            PositionIndicator::Between(ref a, ref b) => {
                let (ax, ay) = consts.get(a).expect("Invalid");

                let (bx, by) = consts.get(b).expect("invalid");

                solver.assert(x_const.eq((ax + bx).div(Real::from_rational(2, 1))));
                solver.assert(y_const.eq((ay + by).div(Real::from_rational(2, 1))));
            }
        }
    }

    let (shovelx, shovely) = consts.get(&"SHOVEL".to_string()).unwrap();

    let [shovelx, shovely] = solver.solutions([shovelx, shovely], false).next().unwrap();

    println!("SHOVEL is {}, {}", shovelx, shovely);

    let (xx, xy) = consts.get(&"X".to_string()).unwrap();

    let solutions: Vec<_> =  solver.solutions([xx, xy], false).take(100).collect();

    println!("OK {:?}", solver.check());

    println!("X can be at {solutions:?} len {}", solutions.len());

}
