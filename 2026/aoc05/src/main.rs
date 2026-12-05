use std::collections::{HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_A: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_a() {
        assert_eq!(
            parse(TEST_INPUT_A),
            Some(vec![
                MicrowaveOperationA::DecimalAppend(9),
                MicrowaveOperationA::Mul(9),
                MicrowaveOperationA::Div(2),
                MicrowaveOperationA::DecimalReplace(1, 9),
                MicrowaveOperationA::Oct,
                MicrowaveOperationA::Bksp,
            ])
        );
    }

    #[test]
    fn test_b() {
        let btns = parse(TEST_INPUT_A);
        assert!(btns.is_some());
        let btns = btns.unwrap();
        assert_eq!(part_1(&btns), 4268);
    }

    #[test]
    fn test_c() {
        let btns = parse(TEST_INPUT_A);
        assert!(btns.is_some());
        let btns = btns.unwrap();
        assert_eq!(part_2(&btns), 35332647);
    }

    #[test]
    fn test_aa() {
        assert_eq!(MicrowaveOperationA::DecimalAppend(3).apply(0), 3);
        assert_eq!(MicrowaveOperationA::DecimalAppend(3).apply(3), 33);
    }

    #[test]
    fn test_ab() {
        assert_eq!(MicrowaveOperationA::Mul(11).apply(0), 0);
        assert_eq!(MicrowaveOperationA::Mul(11).apply(123), 1353);
    }

    #[test]
    fn test_ac() {
        assert_eq!(MicrowaveOperationA::Div(7).apply(118), 16);
        assert_eq!(MicrowaveOperationA::Div(7).apply(16), 2);
    }

    #[test]
    fn test_ad() {
        assert_eq!(MicrowaveOperationA::DecimalReplace(1, 8).apply(101), 808);
        assert_eq!(MicrowaveOperationA::DecimalReplace(0, 8).apply(0), 8);
    }

    #[test]
    fn test_ae() {
        assert_eq!(MicrowaveOperationA::Oct.apply(123), 173);
        assert_eq!(MicrowaveOperationA::Oct.apply(173), 255);
    }

    #[test]
    fn test_af() {
        assert_eq!(MicrowaveOperationA::Bksp.apply(26), 2);
        assert_eq!(MicrowaveOperationA::Bksp.apply(2), 0);
        assert_eq!(MicrowaveOperationA::Bksp.apply(0), 0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MicrowaveOperationA {
    DecimalAppend(u32),
    Mul(u32),
    Div(u32),
    DecimalReplace(u32, u32),
    Oct,
    Bksp,
}

impl MicrowaveOperationA {
    fn to_digits(v: u32, base: u32) -> Vec<u32> {
        let mut digits = Vec::new();
        let mut v = v;
        digits.push(v % base);
        v = v / base;
        while v > 0 {
            digits.push(v % base);
            v = v / base;
        }
        digits.reverse();
        return digits;
    }

    fn from_digits(digits: Vec<u32>) -> u32 {
        // using horner scheme
        let mut res = 0;

        for d in digits {
            res = res * 10 + d;
        }

        return res;
    }

    fn apply(&self, v: u32) -> u32 {
        return match self {
            MicrowaveOperationA::DecimalAppend(a) => v * 10 + a,
            MicrowaveOperationA::Mul(m) => v * m,
            MicrowaveOperationA::Div(d) => v / d,
            MicrowaveOperationA::DecimalReplace(f, t) => {
                let mut digits = Self::to_digits(v, 10);
                for d in digits.iter_mut() {
                    *d = if *d == *f { *t } else { *d };
                }
                Self::from_digits(digits)
            }
            MicrowaveOperationA::Oct => Self::from_digits(Self::to_digits(v, 8)),
            MicrowaveOperationA::Bksp => v / 10,
        };
    }
}

fn parse(button_list: &str) -> Option<Vec<MicrowaveOperationA>> {
    let mut res: Vec<MicrowaveOperationA> = Vec::with_capacity(6);

    for tok in button_list.split_whitespace() {
        if tok == "[bksp]" {
            res.push(MicrowaveOperationA::Bksp);
            continue;
        }

        if tok == "[oct]" {
            res.push(MicrowaveOperationA::Oct);
            continue;
        }

        let tokl = tok.len();
        if tokl < 3 {
            return None;
        }
        let tokc: Vec<char> = tok.chars().collect();
        if tokc[0] != '[' || tokc[tokl - 1] != ']' {
            return None;
        }

        if tokc[1] == '*' {
            let v: u32 = tok[2..(tokl - 1)].parse().ok()?;
            res.push(MicrowaveOperationA::Mul(v));
            continue;
        }

        if tokc[1] == '/' {
            let v: u32 = tok[2..(tokl - 1)].parse().ok()?;
            res.push(MicrowaveOperationA::Div(v));
            continue;
        }

        if let Some(idx) = tok.find("->") {
            let from: u32 = tok[1..(idx)].parse().ok()?;
            let to: u32 = tok[(idx + 2)..(tokl - 1)].parse().ok()?;

            if from > 9 || to > 9 {
                return None;
            }

            res.push(MicrowaveOperationA::DecimalReplace(from, to));
            continue;
        }

        let v: u32 = tok[1..(tokl - 1)].parse().ok()?;
        res.push(MicrowaveOperationA::DecimalAppend(v));
    }

    return Some(res);
}

fn part_1(button_list: &Vec<MicrowaveOperationA>) -> u32 {
    // breadth first search
    let mut seen: HashSet<u32> = HashSet::new();

    // VecDeque<(value, num_steps_so_far)>
    let mut queue: VecDeque<(u32, usize)> = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((value, num_steps_so_far)) = queue.pop_front() {
        for btn in button_list {
            let new_v = btn.apply(value);
            seen.insert(new_v);
            if num_steps_so_far < 2 {
                queue.push_back((new_v, num_steps_so_far + 1));
            }
        }
    }

    return seen.iter().sum();
}

fn part_2(button_list: &Vec<MicrowaveOperationA>) -> u32 {
    // breadth first search
    let mut seen: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        for btn in button_list {
            let new_v = btn.apply(value);
            if new_v >= 10000 {
                continue;
            }
            if seen.insert(new_v) {
                queue.push_back(new_v);
            }
        }
    }

    return seen.iter().sum();
}
fn main() {
    if let Some(button_list) = parse(INPUT) {
        println!("Part 1: {0}", part_1(&button_list));
        println!("Part 2: {0}", part_2(&button_list));
    }
    println!("Done.");
}
