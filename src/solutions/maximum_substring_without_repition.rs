use std::{
    collections::HashSet,
    io::{self, Write},
};

use crate::{solution::Solution, utils::Scanner};

pub struct MaximumSubstringWithoutRepition {}

impl MaximumSubstringWithoutRepition {
    fn length_of_maximum_substring(&self, input_string: String) -> i32 {
        let input_chars: Vec<char> = input_string.chars().collect();
        let is_len: usize = input_chars.len();
        let mut left: usize = 0;
        let mut right: usize = 0;

        let mut seen: HashSet<char> = HashSet::new();
        let mut res: i32 = 0;

        while right >= left && right < is_len {
            if seen.contains(&input_chars[right]) {
                // no plus 1 required, as right is already to be excluded
                let cur: i32 = (right - left) as i32;
                res = res.max(cur);

                seen.remove(&input_chars[left]);
                left += 1;
            } else {
                seen.insert(input_chars[right]);
                right += 1;
            }
        }

        let final_val: i32 = (right - left) as i32;
        res.max(final_val)
    }
}

impl Solution for MaximumSubstringWithoutRepition {
    fn name(&self) -> &str {
        "maximum_substring_without_repition"
    }

    fn solve(&self) -> Option<Box<dyn std::any::Any>> {
        let mut sc: Scanner = Scanner::new();

        print!("Enter the input string: ");
        io::stdout().flush().unwrap();
        let input_string: String = sc.next();

        let res: i32 = self.length_of_maximum_substring(input_string);

        Some(Box::new(res))
    }
}
