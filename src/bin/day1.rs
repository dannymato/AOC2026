use std::collections::BTreeMap;

use aoc2026::{read_file_from_args, read_lines_into_ints};

fn main() -> Result<(), String> {
   let file = read_file_from_args().map_err(|s| s.to_string())?;

   let ints = read_lines_into_ints(file)?;

   let mut map = BTreeMap::new();

   for int in ints {
       map.entry(int).and_modify(|i| *i += 1).or_insert(1);
   }

   let mut pairs: Vec<(&u32, &i32)> = map.iter().collect();

   println!("All pairs {:?}", pairs);

   pairs.sort_by(|(_, a), (_, b)| (**b).cmp(*a));

   println!("All pairs sorted {:?}", pairs);
   let top_3: Vec<u32> = pairs.iter().take(3).map(|(a, _)| **a).collect();

   println!("Top 3 {:?}", top_3);

   let prod: u32 = top_3.iter().product();

   println!("Product of highest is {prod}");

   Ok(())
}
