# Notes



```rust
// use .as_ref() or as_mut()
// then unwrap()
let new_input = input.lines().fold(String::new(), |mut acc, l| {
    let (s, n) = l.split_once(" ").unwrap();
    acc.push_str(&format!("{s}?{s}?{s}?{s}?{s} {n},{n},{n},{n},{n}\n"));
    acc
});
let input = input
    .lines()
    .map(|l| {
        let (s, n) = l.split_once(" ").unwrap();
        (
            s.as_bytes(),
            n.split(",").map(|n| n.parse().unwrap()).collect::<Vec<_>>(),
        )
    })
    .collect()

fn solve(s: &[u8], in_group: Option<usize>, cons: &[usize]) -> usize {
    if s.is_empty() {
        return match in_group {
            Some(n) if cons == &[n] => 1,
            None if cons.is_empty() => 1,
            _ => 0,
        };
    }
    match (s[0], in_group, cons) {
        (b'.', None, _) | (b'?', None, []) => solve(&s[1..], None, cons),
        (b'.' | b'?', Some(n), [e, ..]) if n == *e => solve(&s[1..], None, &cons[1..]),
        (b'#' | b'?', Some(n), [e, ..]) if n < *e => solve(&s[1..], Some(n + 1), cons),
        (b'#', None, [_, ..]) => solve(&s[1..], Some(1), cons),
        (b'?', None, _) => solve(&s[1..], None, cons) + solve(&s[1..], Some(1), cons),
        _ => 0,
    }
}
////////////////////////////////////////////////////////////////////////////
////////////////////////////////////////////////////////////////////////////
////////////////////////////////////////////////////////////////////////////
////////////////////////////////////////////////////////////////////////////
let (spring, counts) = line.split_once(' ').unwrap();

let spring = std::iter::once(spring).cycle().take(5).join("?");

let counts = counts
    .split(',')
    .map(|number| number.parse::<usize>().unwrap())
    .collect_vec();
let n = counts.len();

solve(&spring, counts.into_iter().cycle().take(5 * n))



fn solve(spring: &str, counts: impl Iterator<Item = usize>) -> usize {
    let counts = counts.collect_vec();

    let spring = format!(".{}", spring.trim_end_matches('.'));
    let spring = spring.chars().collect_vec();

    let mut dp = vec![0; spring.len() + 1];
    dp[0] = 1;

    for (i, _) in spring.iter().take_while(|&&c| c != '#').enumerate() {
        dp[i + 1] = 1;
    }

    for count in counts {
        let mut n_dp = vec![0; spring.len() + 1];
        let mut chunk = 0;

        for (i, &c) in spring.iter().enumerate() {
            if c != '.' {
                chunk += 1;
            } else {
                chunk = 0;
            }

            if c != '#' {
                n_dp[i + 1] += n_dp[i];
            }

            if chunk >= count && spring[i - count] != '#' {
                n_dp[i + 1] += dp[i - count];
            }
        }

        dp = n_dp;
    }

    *dp.last().unwrap()
}





```
# 2nd solution

```rust
use std::collections::HashMap;
use std::fs;

fn calculate_solutions(characters: &Vec<char>, integers: &Vec<u128>, memoization: &mut HashMap<(Vec<u128>, Vec<char>), u128>) -> u128 {
    if characters.is_empty() {
        if integers.is_empty() {
            return 1;
        } else {
            return 0;
        }
    }

    match characters[0] {
        '.' => calculate_solutions(&characters[1..].to_vec(), integers, memoization),
        '#' => calculate_hash_solutions(integers, characters, memoization),
        '?' => calculate_solutions(&characters[1..].to_vec(), integers, memoization) + calculate_hash_solutions(integers, characters, memoization),
        _ => panic!(">.> WHAT DID YOU DO?"),
    }
}

fn calculate_hash_solutions(integers: &Vec<u128>, characters: &Vec<char>, memoization: &mut HashMap<(Vec<u128>, Vec<char>), u128>) -> u128 {
    if let Some(&result) = memoization.get(&(integers.clone(), characters.clone())) {
        return result;
    }

    if integers.is_empty() {
        return 0;
    }

    let x = integers[0] as usize;
    if characters.len() < x {
        return 0;
    }
    for i in 0..x {
        if characters[i] == '.' {
            return 0;
        }
    }
    if characters.len() == x {
        if integers.len() == 1 {
            return 1;
        }
        return 0;
    }
    if characters[x] == '#' {
        return 0;
    }
    let result = calculate_solutions(&characters[(x + 1)..].to_vec(), &integers[1..].to_vec(), memoization);
    memoization.insert((integers.clone(), characters.clone()), result);
    result
}

fn main() {
    let input = fs::read_to_string("src/input.in").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut data_rows = Vec::new();
    let mut memoization = HashMap::new();

    for line in &lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let springs = parts[0].chars().collect();
        let groups: Vec<u128> = parts[1].split(',').map(|s| s.parse().unwrap()).collect();
        data_rows.push((springs, groups));
    }

    let total: u128 = data_rows.iter().map(|(springs, groups)| calculate_solutions(springs, groups, &mut memoization)).sum();

    println!("Part1: {}", total);

    data_rows.clear();

    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let springs: Vec<&str> = parts[0].split('?').collect();
        let groups: Vec<&str> = parts[1].split(',').collect();

        let new_springs: String = springs.iter().cycle().take(springs.len() * 5).cloned().collect::<Vec<&str>>().join("?");
        let new_groups: String = groups.iter().cycle().take(groups.len() * 5).cloned().collect::<Vec<&str>>().join(",");

        let springs_chars: Vec<char> = new_springs.chars().collect();
        let groups_int: Vec<u128> = new_groups.split(',').map(|s| s.parse().unwrap()).collect();

        data_rows.push((springs_chars, groups_int));
    }

    let total: u128 = data_rows.iter().map(|(springs, groups)| calculate_solutions(springs, groups, &mut memoization)).sum();
    println!("Part2: {}", total);
}
```
