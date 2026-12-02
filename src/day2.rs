use std::collections::HashMap;

fn robot_distance(program: &str) -> usize {
    let field = "roygbvroygbv";
    let mut current_position = 1;
    let mut distance = 0;
    for character in program.chars().filter(|x| field.contains(*x)) {
        distance += field[current_position..].find(character).unwrap() + 1;
        current_position = field.find(character).unwrap() + 1;
    }
    distance
}

fn robot_max_distance(program: &str) -> usize {
    let field = "roygbvroygbv";
    let mut current_position = 1;
    let mut total_distance = 0;
    fn distance(current_position: usize, character: char) -> usize {
        "roygbvroygbv"[current_position..].find(character).unwrap() + 1
    }

    let mut letter_counts = HashMap::new();
    
    for character in program.chars().filter(|x| field.contains(*x)) {
        letter_counts.entry(character).and_modify(|x| *x += 1).or_insert(1);
    }
    while letter_counts.len() > 0 {
        let mut letters = letter_counts.keys().collect::<Vec<_>>();
        letters.sort_by_key(|letter| distance(current_position, **letter));
        letters.reverse();
        let best_letter = *letters[0];
        total_distance += distance(current_position, best_letter);
        current_position = field.find(best_letter).unwrap() + 1;
        *letter_counts.get_mut(&best_letter).unwrap() -= 1;
        if letter_counts[&best_letter] == 0 { 
            letter_counts.remove(&best_letter);
        }
    }
    total_distance
}

#[test]
fn part1_test_examples() {
    assert_eq!(robot_distance("obbvb"), 16);
    assert_eq!(robot_distance("roygbv"), 11);
    assert_eq!(robot_distance("vbgyor"), 30);
    assert_eq!(robot_distance("vvvvvv"), 35);
}

#[test]
fn part1_actual_problem() {
    assert_eq!(robot_distance(include_str!("day2.input")), 3337)
}

#[test]
fn part2_test_examples() {
    assert_eq!(robot_max_distance("rybryb"), 32);
    assert_eq!(robot_max_distance("vrvbvg"), 33);
    assert_eq!(robot_max_distance("groovyyoyo"), 55);
    assert_eq!(robot_max_distance("roygbvroygbvroygbv"), 103);
}

#[test]
fn part2_actual_problem() {
    assert_eq!(robot_max_distance(include_str!("day2.input")), 5539)
}