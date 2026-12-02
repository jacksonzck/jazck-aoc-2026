use std::collections::HashMap;

fn three_most_common_ids(id_list: &str) -> i32 {
    let mut id_counts = HashMap::new();
    for number in id_list.split_whitespace().filter_map(|x| x.parse::<i32>().ok()) {
        id_counts.entry(number).and_modify(|x| {*x += 1}).or_insert(1);
    }
    let mut id_counts = id_counts.into_iter().collect::<Vec<_>>();
    id_counts.sort_by(|(_, value1), (_, value2)| value1.cmp(value2));
    id_counts.reverse();
    id_counts[..3].iter().map(|(key, _)| *key).reduce(|a, b| a * b).unwrap()
}

fn three_least_common_ids(id_list: &str) -> i32 {
    let mut id_counts = HashMap::new();
    for number in id_list.split_whitespace().filter_map(|x| x.parse::<i32>().ok()) {
        id_counts.entry(number).and_modify(|x| {*x += 1}).or_insert(1);
    }
    let mut id_counts = id_counts.into_iter().collect::<Vec<_>>();
    id_counts.sort_by(|(_, value1), (_, value2)| value1.cmp(value2));
    id_counts[..3].iter().map(|(key, _)| *key).reduce(|a, b| a * b).unwrap()
}


#[test]
fn part1_test_example() {
    let id_list = "
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";
    assert_eq!(three_most_common_ids(id_list), 186276)
}

#[test]
fn part1_actual_problem() {
    let id_list = include_str!("day1.input");
    assert_eq!(three_most_common_ids(id_list), 76923790);
}

#[test]
fn part2_test_example() {
    let id_list = "
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";
    assert_eq!(three_least_common_ids(id_list), 193050)
}

#[test]
fn part2_actual_problem() {
    let id_list = include_str!("day1.input");
    assert_eq!(three_least_common_ids(id_list), 117046800);
}