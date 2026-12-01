// Advent of Code solver

use std::collections::HashMap;
use std::fs;

#[derive(Debug, PartialEq)]
struct TopLevelStructOneIntPerLine {
    // Accept the input as one attribute - use isize if negative numbers needed
    // For one value per line use a vector of integers
    input_data: Vec<usize>,
}

impl TopLevelStructOneIntPerLine {
    // For one value per line use a vector of integers
    fn new(input_data: Vec<usize>) -> Self {
        TopLevelStructOneIntPerLine { input_data }
    }

    fn from_file(file_path: &str) -> Self {
        // For reading each line into an array
        let raw_content = fs::read_to_string(file_path).expect("Unable to read file");

        // Process the content - for example change number in each line to an integer
        let raw_content_lines = raw_content.lines();
        let processed_content = raw_content_lines
            .map(|line| {
                line.to_string()
                    .parse::<usize>()
                    .expect("Unable to parse string to usize")
            })
            .collect();
        Self::new(processed_content)
    }

    fn solve_part1(mut self) -> usize {
        let mut running_values = HashMap::<usize, usize>::new();

        // Iterate through each value in the list
        while let Some(input_value) = self.input_data.pop() {
            let myval = running_values.entry(input_value).or_default();

            *myval += 1;

            // If the total for this value is higher than the top three, insert it
        }

        // Unpack the top value tracking to a vector of key/value tuple pairs
        let mut top_values: Vec<_> = running_values.iter().collect();

        // Sort the top values by value but include the **keys** since that's how to derive the answer
        top_values.sort_by(|input_number, count_of_occurrences| {
            count_of_occurrences.1.cmp(input_number.1)
        });

        // Compute the product of the three input numbers with the highest counts
        let mut answer = 1;
        for (input_number, _count_of_occurrences) in top_values.into_iter().take(3) {
            answer *= input_number;
        }
        answer
    }

    fn solve_part2(mut self) -> usize {
        let mut running_values = HashMap::<usize, usize>::new();

        // Iterate through each value in the list
        while let Some(input_value) = self.input_data.pop() {
            let myval = running_values.entry(input_value).or_default();

            *myval += 1;

            // If the total for this value is higher than the top three, insert it
        }

        // Unpack the top value tracking to a vector of key/value tuple pairs
        let mut top_values: Vec<_> = running_values.iter().collect();

        // Sort the top values by value but include the **keys** since that's how to derive the answer
        top_values.sort_by(|input_number, count_of_occurrences| {
            input_number.1.cmp(count_of_occurrences.1)
        });

        // Compute the product of the three input numbers with the highest counts
        let mut answer = 1;
        for (input_number, _count_of_occurrences) in top_values.into_iter().take(3) {
            answer *= input_number;
        }
        answer
    }
}

fn main() {
    println!("Hello world");
    let input_file = "input.txt";

    let top_level = TopLevelStructOneIntPerLine::from_file(input_file);

    //println!("Part 1 answer: {}", top_level.solve_part1());
    println!("Part 2 answer: {}", top_level.solve_part2());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input_file = "test_input.txt";
        let top_level = TopLevelStructOneIntPerLine::from_file(input_file);
        // Check against the value provided in the example
        assert_eq!(top_level.solve_part1(), 186276);
    }

    #[test]
    fn test_part2() {
        let input_file = "test_input.txt";
        let top_level = TopLevelStructOneIntPerLine::from_file(input_file);
        // Check against the value provided in the example
        assert_eq!(top_level.solve_part2(), 193050);
    }
}
