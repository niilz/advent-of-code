use std::collections::HashMap;

use inputs::fetch_input;

fn main() {
    let mut data = fetch_input(1);
    data.sort();
    let nums =
        data.iter()
            .filter_map(|x| x.parse::<u64>().ok())
            .fold(HashMap::new(), |mut map, num| {
                map.entry(num).and_modify(|num| *num += 1).or_insert(1);
                map
            });

    let mut sorted_by_count = nums.iter().collect::<Vec<_>>();
    sorted_by_count.sort_by_key(|a| a.1);
    let highest = sorted_by_count
        .iter()
        .rev()
        .take(3)
        .fold(1, |total, (num, _count)| total * *num);

    println!("{highest:?}");
}
