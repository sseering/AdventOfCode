const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_A: &'static str = "rgbrgbrgbr";
    const TEST_INPUT_B: &'static str = "?rv";
    const TEST_INPUT_C: &'static str = "o??v???y";
    const TEST_INPUT_D: &'static str = "??bg?v??";
    const TEST_INPUT_E: &'static str = "??b?????";
    const TEST_INPUT_F: &'static str = "???";
    const TEST_INPUT_G: &'static str = "?ooo";

    const TEST_INPUT_AA: &'static str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const TEST_INPUT_AB: &'static str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_aa() {
        assert_eq!(part_1(TEST_INPUT_AA), Some(16));
    }

    #[test]
    fn test_ab() {
        assert_eq!(part_2(TEST_INPUT_AB), Some(16));
    }

    #[test]
    fn test_a() {
        assert_eq!(part_1_line(TEST_INPUT_A), Some(3));
    }

    #[test]
    fn test_b() {
        assert_eq!(part_1_line(TEST_INPUT_B), Some(2));
    }

    #[test]
    fn test_c() {
        assert_eq!(part_1_line(TEST_INPUT_C), Some(5));
    }

    #[test]
    fn test_d() {
        assert_eq!(part_1_line(TEST_INPUT_D), Some(4));
    }

    #[test]
    fn test_e() {
        assert_eq!(part_1_line(TEST_INPUT_E), Some(1));
    }

    #[test]
    fn test_f() {
        assert_eq!(part_1_line(TEST_INPUT_F), Some(1));
    }

    #[test]
    fn test_g() {
        assert_eq!(part_1_line(TEST_INPUT_G), Some(1));
    }
}

fn part_1_line(barcode: &str) -> Option<usize> {
    let barcode: Vec<char> = barcode.chars().collect();

    let mut len_1_solution = '?';
    for c in &barcode {
        match c {
            'r' | 'o' | 'y' | 'g' | 'b' | 'v' => {
                if len_1_solution == '?' {
                    len_1_solution = *c
                } else if len_1_solution == *c {
                    /* nothing */
                } else {
                    len_1_solution = '_';
                }
            }
            '?' => { /* nothing */ }
            _ => {
                return None;
            }
        }
    }
    if len_1_solution != '_' {
        return Some(1);
    }

    let bc_len = barcode.len();
    const GIVE_UP_AT_THIS_LENGTH: usize = 3000;
    'contradiction: for instr_len in 2..GIVE_UP_AT_THIS_LENGTH {
        let mut instr: Vec<char> = vec!['?'; instr_len];
        for instr_idx in 0..instr_len {
            let mut to_read: usize = instr_idx;
            while to_read < bc_len {
                let bc_val = barcode[to_read];
                to_read += instr_len;

                if bc_val == '?' {
                    continue;
                }

                if instr[instr_idx] == '?' {
                    instr[instr_idx] = bc_val;
                } else {
                    if instr[instr_idx] != bc_val {
                        continue 'contradiction;
                    }
                }
            }
        }
        return Some(instr_len);
    }

    return None;
}

fn part_1(barcode: &str) -> Option<usize> {
    let barcode = barcode.trim();

    let mut res = 0;
    for line in barcode.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        res += part_1_line(line)?;
    }

    return Some(res);
}

fn part_2(barcode: &str) -> Option<usize> {
    let oneline: String = barcode.lines().collect();
    return part_1_line(&oneline);
}

fn main() {
    println!("Part 1: {0:?}", part_1(INPUT));
    println!("Part 2: {0:?}", part_2(INPUT));
    println!("Done.");
}
