#[cfg(test)]
mod tests {
    use super::*;

    fn gen_test_input_vec() -> Vec<char> {
        vec!['a', 'b', 'c', 'd', 'e']
    }

    #[test]
    fn test_a() {
        assert_eq!(
            part_1_naive(gen_test_input_vec(), 60, 8),
            String::from("dceacbed")
        );
    }

    fn part_1_naive_(seed: Vec<char>, n_max: usize) -> String {
        let mut seed = seed;
        for n in 1..=n_max {
            let start_idx = n - 1;
            let mut walk = start_idx + n - 1;
            while walk > start_idx {
                seed.push(seed[walk]);
                walk = walk.wrapping_sub(1);
            }
            seed.push(seed[walk]);
        }
        return seed.iter().collect();
    }

    #[test]
    fn test_b() {
        assert_eq!(
            part_1_naive_(gen_test_input_vec(), 11),
            String::from("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc")
        );
    }

    fn predict_len(seed: Vec<char>, n_max: usize) -> usize {
        let res = seed.len() + (n_max * (n_max + 1)) / 2;
        return res;
    }

    #[test]
    fn test_c() {
        for n in 1..=11 {
            assert_eq!(
                part_1_naive_(gen_test_input_vec(), n).len(),
                predict_len(gen_test_input_vec(), n)
            );
        }
    }

    #[test]
    fn test_d() {
        let s = 6;
        let l = 1;
        assert_eq!(
            part_1_naive(gen_test_input_vec(), s, l),
            part_1_2(gen_test_input_vec(), s, l)
        );
        let s = 7;
        let l = 2;
        assert_eq!(
            part_1_naive(gen_test_input_vec(), s, l),
            part_1_2(gen_test_input_vec(), s, l)
        );
        let s = 9;
        let l = 3;
        assert_eq!(
            part_1_naive(gen_test_input_vec(), s, l),
            part_1_2(gen_test_input_vec(), s, l)
        );
        let s = 12;
        let l = 4;
        assert_eq!(
            part_1_naive(gen_test_input_vec(), s, l),
            part_1_2(gen_test_input_vec(), s, l)
        );
        let s = 16;
        let l = 5;
        assert_eq!(
            part_1_naive(gen_test_input_vec(), s, l),
            part_1_2(gen_test_input_vec(), s, l)
        );
    }

    #[test]
    fn test_e() {
        assert_eq!(
            part_1_naive(gen_test_input_vec(), 60, 8),
            part_1_2(gen_test_input_vec(), 60, 8)
        );
    }

    #[test]
    fn test_f() {
        assert_eq!(
            part_1_2(gen_test_input_vec(), 60 + 100000000000000, 8),
            String::from("edebcaac")
        );
    }
}

fn part_1_naive(seed: Vec<char>, pw_start: usize, pw_len: usize) -> String {
    let len_goal = pw_start + pw_len;
    let mut seed = seed;
    let mut n = 1;
    while seed.len() < len_goal {
        let start_idx = n - 1;
        let mut walk = start_idx + n - 1;
        while walk > start_idx {
            seed.push(seed[walk]);
            walk = walk.wrapping_sub(1);
        }
        seed.push(seed[walk]);
        n += 1;
    }
    // eprintln!("biggest n {0}", n);
    let pw_start = pw_start - 1;
    let pw_end = pw_start + pw_len;
    return seed[pw_start..pw_end].iter().collect();
}

fn part_1_2(seed: Vec<char>, pw_start: usize, pw_len: usize) -> String {
    let required_len = pw_start + pw_len;
    let mut n_max = 1;
    let seedl = seed.len();

    fn predict_len(seedl: usize, n_max: usize) -> usize {
        let res = seedl + (n_max * (n_max + 1)) / 2;
        return res;
    }

    while predict_len(seedl, n_max) < required_len {
        n_max += 1;
    }

    // eprintln!("n_max {0}", n_max);
    let pw_start = pw_start - 1;
    let pw_end = pw_start + pw_len;
    let mut res: Vec<char> = Vec::with_capacity(pw_len);

    for mut char_idx in pw_start..pw_end {
        for n in (1..=n_max).rev() {
            let ns = predict_len(seedl, n - 1);
            let ne = predict_len(seedl, n);
            // eprintln!("n {0:>4}, in {1:>5}..{2:>5} ?", n, ns, ne);

            if char_idx < ns || char_idx >= ne {
                // eprintln!("no in n-range");
                continue;
            }

            let new_idx = (n - 1) * 2 - (char_idx - ns);
            // eprintln!(
            //     "char_idx {0:>4} n {1:>4} from {2:>4} to {3:>4}",
            //     0, n, char_idx, new_idx
            // );
            char_idx = new_idx;
        }

        res.push(seed[char_idx]);
    }

    return res.iter().collect();
}

fn gen_input_vec() -> Vec<char> {
    vec!['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h']
}

fn main() {
    const INPUT_START: usize = 100;
    const INPUT_LEN: usize = 10;

    println!(
        "Part 1 naive: {0}",
        part_1_naive(gen_input_vec(), INPUT_START, INPUT_LEN)
    );
    println!(
        "Part 1: {0}",
        part_1_2(gen_input_vec(), INPUT_START, INPUT_LEN)
    );
    println!(
        "Part 2: {0}",
        part_1_2(gen_input_vec(), INPUT_START + 100000000000000, INPUT_LEN)
    );

    println!("Done.");
}
