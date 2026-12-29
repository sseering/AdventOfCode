const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "
20
15
10
5
5
";

    #[test]
    fn test_a() {
        assert_eq!(parse(TEST_INPUT), Ok(vec![20, 15, 10, 5, 5]));
    }

    #[test]
    fn test_b() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_ok());
        let inp = inp.unwrap();
        assert_eq!(part_1(25, &inp), 4);
    }

    #[test]
    fn test_c() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_ok());
        let inp = inp.unwrap();
        assert_eq!(part_2(25, &inp), Some(3));
    }
}

fn parse(input: &str) -> Result<Vec<usize>, ()> {
    let mut res = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        res.push(line.parse().map_err(|_| ())?);
    }

    return Ok(res);
}

fn part_1_recursive(
    goal: usize,
    containers: &Vec<usize>,
    idx: usize,
    selectors: Vec<usize>,
    len_m_1: usize,
    counter: &mut usize,
) {
    if idx == len_m_1 {
        let sum_so_far: usize = containers[0..idx]
            .iter()
            .zip(selectors[0..idx].iter())
            .map(|(c, s)| c * s)
            .sum();
        if sum_so_far == goal {
            *counter = *counter + 1;
        } else if sum_so_far + containers[idx] == goal {
            *counter = *counter + 1;
        }
        return;
    };

    let mut sel = selectors.clone();
    sel[idx] = 0;
    part_1_recursive(goal, containers, idx + 1, sel, len_m_1, counter);

    let mut sel = selectors.clone();
    sel[idx] = 1;
    part_1_recursive(goal, containers, idx + 1, sel, len_m_1, counter);
}

fn part_1(goal: usize, containers: &Vec<usize>) -> usize {
    let mut res = 0;
    let len = containers.len();

    part_1_recursive(goal, containers, 0, vec![0; len], len - 1, &mut res);

    return res;
}

fn part_2_recursive(
    goal: usize,
    containers: &Vec<usize>,
    idx: usize,
    selectors: Vec<usize>,
    len_m_1: usize,
    counters: &mut Vec<usize>,
) {
    if idx == len_m_1 {
        let (sum_so_far, num_containers_used): (usize, usize) = containers[0..idx]
            .iter()
            .zip(selectors[0..idx].iter())
            .map(|(c, s)| (c * s, s))
            .fold((0, 0), |(sum_a, counter_a), (sum_b, counter_b)| {
                (sum_a + sum_b, counter_a + counter_b)
            });
        if sum_so_far == goal {
            counters[num_containers_used] = counters[num_containers_used] + 1;
        } else if sum_so_far + containers[idx] == goal {
            counters[num_containers_used + 1] = counters[num_containers_used + 1] + 1;
        }
        return;
    };

    let mut sel = selectors.clone();
    sel[idx] = 0;
    part_2_recursive(goal, containers, idx + 1, sel, len_m_1, counters);

    let mut sel = selectors.clone();
    sel[idx] = 1;
    part_2_recursive(goal, containers, idx + 1, sel, len_m_1, counters);
}

fn part_2(goal: usize, containers: &Vec<usize>) -> Option<usize> {
    let len = containers.len();
    let mut counters = vec![0; len];

    part_2_recursive(goal, containers, 0, vec![0; len], len - 1, &mut counters);

    for v in counters {
        if v != 0 {
            return Some(v);
        }
    }

    return None;
}

fn main() {
    if let Ok(inp) = parse(INPUT) {
        println!("Part 1: {0}", part_1(150, &inp));
        println!("Part 2: {0:?}", part_2(150, &inp));
    }
    println!("Done.");
}
