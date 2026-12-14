// Advent of Code solver

use std::fs;

//type TreeCoordinate = (usize, usize);

#[derive(Debug, PartialEq)]
struct TreeMap {
    // For a graph type of problem use a vector of vectors
    parsed_map: Vec<Vec<bool>>,
}

impl TreeMap {
    // For one value per line use a vector of integers
    // If negative numbers needed, change to usize
    fn new(parsed_map: Vec<Vec<bool>>) -> Self {
        TreeMap { parsed_map }
    }

    fn from_file(file_path: &str) -> Self {
        // For reading each line into an array
        let raw_content = fs::read_to_string(file_path).expect("Unable to read file");

        let processed_contents: Vec<Vec<bool>> = raw_content
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '#' => true,
                        _ => false,
                    })
                    .collect()
            })
            .collect();

        println!(
            "Creating struct with processed contents: {:?}",
            processed_contents
        );
        Self::new(processed_contents)
    }

    fn is_tree(&self, row: usize, column: usize) -> bool {
        self.parsed_map[row][column] == true
    }
}

fn main() {
    println!("Hello world");
    let input_file = "test_input.txt";

    let _top_level = TreeMap::from_file(input_file);

    //println!("Part 1 answer: {}", top_level.solve_part1());
    //println!("Part 2 answer: {}", top_level.solve_part2());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_file_top_level_multiple_ints_per_line() {
        let input_file = "test_input.txt";
        let tree_map = TreeMap::from_file(input_file);
        assert_eq!(
            tree_map.parsed_map,
            vec![
                vec![true, false, false, false, true],
                vec![false, false, false, false, false],
                vec![false, false, false, false, false],
                vec![false, false, false, false, false],
                vec![true, false, false, false, true],
            ]
        )
    }

    #[test]
    fn test_is_tree_for_known_good_boundaries() {
        let input_file = "test_input.txt";
        let tree_map = TreeMap::from_file(input_file);

        assert!(tree_map.is_tree(0, 0));
        assert!(!tree_map.is_tree(0, 1));
        assert!(!tree_map.is_tree(2, 3));
        assert!(tree_map.is_tree(4, 4));
    }

    #[test]
    fn test_is_tree_out_of_bounds() {
        let input_file = "test_input.txt";
        let tree_map = TreeMap::from_file(input_file);

        assert!(tree_map.is_tree(6, 7), "\n@@@@@@ Come back and fix boundary handling!\n@@@@@@@@@@@@@");
    }

    //#[test]
    //fn test_part1() {
    //    assert_eq!(5, 6);
    //}
    //
    //#[test]
    //fn test_part2() {
    //    assert_eq!(22, 10);
    //}
}
