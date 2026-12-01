use std::collections::HashMap;
const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &'static str = "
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
76
";

    #[test]
    fn test_a() {
        let container_list = parse_1(TEST_INPUT);
        assert!(container_list.is_some());
        let container_list = container_list.unwrap();
        assert_eq!(part_1(&container_list), 186276);
    }

    #[test]
    fn test_b() {
        let container_list = parse_1(TEST_INPUT);
        assert!(container_list.is_some());
        let container_list = container_list.unwrap();
        assert_eq!(part_2(&container_list), 193050);
    }
}

fn parse_1(input: &str) -> Option<Vec<i32>> {
    input.trim().lines().map(|l| l.parse().ok()).collect()
}

#[derive(Clone, Copy, Debug)]
struct IdAndCount {
    container_id: i32,
    count: usize,
}

impl PartialEq for IdAndCount {
    fn eq(&self, other: &Self) -> bool {
        return self.count == other.count;
    }
}

impl Ord for IdAndCount {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.count.cmp(&other.count);
    }
}

impl PartialOrd for IdAndCount {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        return Some(self.cmp(other));
    }
}

impl Eq for IdAndCount {}

fn part_1(container_list: &Vec<i32>) -> i32 {
    let mut counter: HashMap<i32, usize> = HashMap::new();

    let mut top_res: [IdAndCount; 3] = [
        IdAndCount {
            container_id: 0,
            count: 0,
        },
        IdAndCount {
            container_id: 0,
            count: 0,
        },
        IdAndCount {
            container_id: 0,
            count: 0,
        },
    ];

    for container_id in container_list {
        let entry = counter.entry(*container_id).or_insert(0);
        *entry = *entry + 1;
        let count: usize = *entry;

        let mut new_res = IdAndCount {
            container_id: *container_id,
            count,
        };

        if new_res > top_res[0] {
            if new_res.container_id == top_res[0].container_id {
                top_res[0].count = new_res.count;
                new_res.count = 0;
            } else {
                std::mem::swap(&mut new_res, &mut top_res[0]);
            }
        }
        if new_res > top_res[1] {
            if new_res.container_id == top_res[1].container_id {
                top_res[1].count = new_res.count;
                new_res.count = 0;
            } else {
                std::mem::swap(&mut new_res, &mut top_res[1]);
            }
        }
        if new_res > top_res[2] {
            if new_res.container_id == top_res[2].container_id {
                top_res[2].count = new_res.count;
                // new_res.count = 0;
            } else {
                std::mem::swap(&mut new_res, &mut top_res[2]);
            }
        }
    }

    return top_res[0].container_id * top_res[1].container_id * top_res[2].container_id;
}

fn part_2(container_list: &Vec<i32>) -> i32 {
    let mut counter: HashMap<i32, usize> = HashMap::new();

    for container_id in container_list {
        let entry = counter.entry(*container_id).or_insert(0);
        *entry = *entry + 1;
    }

    let mut all_containers: Vec<IdAndCount> = counter
        .iter()
        .map(|(val, ctr)| IdAndCount {
            container_id: *val,
            count: *ctr,
        })
        .collect();
    all_containers.sort();

    return all_containers[0].container_id
        * all_containers[1].container_id
        * all_containers[2].container_id;
}

fn main() {
    if let Some(container_list) = parse_1(INPUT) {
        println!("Part 1: {0}", part_1(&container_list));
        println!("Part 2: {0}", part_2(&container_list));
    }
    println!("Done.");
}
