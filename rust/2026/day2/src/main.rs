// Advent of Code solver

use std::collections::HashMap;

fn find_next_position(current_position: char, next_position: char) -> isize {
    let postitions: HashMap<char, isize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let next_position_num = postitions.get(&next_position).unwrap();
    let current_position_num = postitions.get(&current_position).unwrap();

    let mut steps = 0;
    if next_position_num > current_position_num {
        steps = next_position_num - current_position_num
    } else if next_position_num <= current_position_num {
        steps = next_position_num + 6 - current_position_num
    }

    steps
}

fn calculate_total(input: &str) -> isize {
    // Starts on position 'r'
    let mut current_position = 'r';
    let mut total = 0;

    for char in input.chars() {
        let next_steps = find_next_position(current_position, char);

        total += next_steps;
        current_position = char;
    }
    total
}

fn part1() -> isize {
    calculate_total(
        "vbrvvbbvvrrbrgrgbvvvogobborbvbrggvvgrvbbvgbbbrrvbvbrgvvbrrbgbvbrovvvvoovvbvgorvvbvgbrbvbbrbrgrrrovvorbgrgbrvbvrrrvvvvrobbvrvborrrvbvrvvvorvrgbrbbbgvobbvvvgbobbggbggrrgbovogogvovogrogrvrgvbogbrgbgvorrboggvvvbvvggvvgggvbvorbrbvbvgbrrrvvbvbbgvvvbvbgbobgbgbvvrgroovrvbgbbrbrgbvvogvrrbgbbrvvvoorrrbbrgrgvggvvoovvgvogvbbgbvrvvvgrrbvbrovogbvvovgbgorbrggbrrbrvbrovbvvbrvorgvvrbgvvvoorbbgrvbbbrbrbbgvrrorvvrrbbbovgvrbvbrgbvbbvrvggrbovgbvvrvvvvovbvvorrrvvggogrbbvgbvovggbbgbrrvgrvvrrbovvrrbvvrvgvorobgvbobgrbggvvvbvgbggbrvvoovgbgvvrgrbvvvrrbborbbororvgvbbrrvvbbogrrvvbvobbrbbrvvbvvovvovbovbrbrgbgvbrgrvovvvvrgorrbgbbrgbbbbgrrbgrorrborvvbovovrbgogbgvbvbrrggrvbrbovrbvvrbrovgbgogvbovrrvrgbgrvvvrbggovbbbobbgogrvoovrgrrbobgvrbbbrvrbogbrrvbrovgggggbrovrbvvrbrrbgbvvbvorvbovgbgrgobobrobvvvgbggvboovrrvvbbbgbrvrbbvbbrbgrrbvvvbgvggoborvbbvboobgbbvbogbrrovoobbgvbrvgvborrgrrvvvbovovobrrbovgrvbrgvvgvvbovrgvobvrrvbrgbobbvvbbrgrorvrobbrbbvogbrvbbbvrgrovbvgvvoobobgogoogbbobggrbvrgvvrgbvvbvbgvbobroobobrbvrvbvrbgggovogvrgrbgrovrrvvbbgrrrgbvgrbobbv",
    )
}

fn main() {
    println!("Part 1 answer: {}", part1());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_next_position_sequential() {
        assert_eq!(find_next_position('r', 'o'), 1);
        assert_eq!(find_next_position('o', 'b'), 3);
    }

    #[test]
    fn test_find_next_position_new_series() {
        assert_eq!(find_next_position('b', 'b'), 6);
        assert_eq!(find_next_position('o', 'r'), 5);
        assert_eq!(find_next_position('b', 'y'), 4);
    }

    #[test]
    fn test_calculate_total() {
        assert_eq!(calculate_total("roygbv"), 11);
        assert_eq!(calculate_total("vbgyor"), 30);
        assert_eq!(calculate_total("vvvvvv"), 35);
    }
}
