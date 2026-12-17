use std::collections::HashMap;

use inputs::fetch_input;

fn main() {
    let mut data = fetch_input(1, None);
    data.sort();
    let nums =
        data.iter()
            .filter_map(|x| x.parse::<u64>().ok())
            .fold(HashMap::new(), |mut map, num| {
                map.entry(num).and_modify(|num| *num += 1).or_insert(1);
                map
            });

    let multiply = |total, (num, _): &(&u64, _)| total * *num;

    let mut sorted_by_count = nums.iter().collect::<Vec<_>>();
    sorted_by_count.sort_by_key(|a| a.1);
    let lowest = sorted_by_count.iter().take(3).fold(1, multiply);
    let highest = sorted_by_count.iter().rev().take(3).fold(1, multiply);

    println!("lo: {lowest:?}");
    println!("hi: {highest:?}");
}
