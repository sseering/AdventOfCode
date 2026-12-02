const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_A: &'static str = "obbvb";
    const TEST_INPUT_B: &'static str = "roygbv";
    const TEST_INPUT_C: &'static str = "vbgyor";
    const TEST_INPUT_D: &'static str = "vvvvvv";
    const TEST_INPUT_E: &'static str = "rybryb";
    const TEST_INPUT_F: &'static str = "vrvbvg";
    const TEST_INPUT_G: &'static str = "groovyyoyo";
    const TEST_INPUT_H: &'static str = "roygbvroygbvroygbv";

    #[test]
    fn test_a() {
        assert_eq!(waypoint_dist('r', 'o'), 1);
    }

    #[test]
    fn test_b() {
        assert_eq!(waypoint_dist('o', 'b'), 3);
    }

    #[test]
    fn test_c() {
        assert_eq!(waypoint_dist('b', 'b'), 6);
    }

    #[test]
    fn test_d() {
        assert_eq!(waypoint_dist('b', 'v'), 1);
    }

    #[test]
    fn test_e() {
        assert_eq!(waypoint_dist('v', 'b'), 5);
    }

    #[test]
    fn test_aa() {
        assert_eq!(part_1(TEST_INPUT_A), 16);
    }

    #[test]
    fn test_ab() {
        assert_eq!(part_1(TEST_INPUT_B), 11);
    }

    #[test]
    fn test_ac() {
        assert_eq!(part_1(TEST_INPUT_C), 30);
    }

    #[test]
    fn test_ad() {
        assert_eq!(part_1(TEST_INPUT_D), 35);
    }

    #[test]
    fn test_be() {
        assert_eq!(part_2(TEST_INPUT_E), 32);
    }

    #[test]
    fn test_bf() {
        assert_eq!(part_2(TEST_INPUT_F), 33);
    }

    #[test]
    fn test_bg() {
        assert_eq!(part_2(TEST_INPUT_G), 55);
    }

    #[test]
    fn test_bh() {
        assert_eq!(part_2(TEST_INPUT_H), 103);
    }
}

fn waypoint_dist(from: char, to: char) -> usize {
    let ref_str = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];
    let mut found_1 = false;
    let mut idx_a = 0;
    let mut idx_b = 0;

    for (idx, &c) in ref_str.iter().enumerate() {
        if found_1 {
            if c == to {
                idx_b = idx;
                break;
            }
        } else {
            if c == from {
                idx_a = idx;
                found_1 = true;
            }
        }
    }

    return idx_b - idx_a;
}

fn waypoint_2_idx(wp: char) -> usize {
    match wp {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        _ => 5,
    }
}

fn part_1(waypoint_program: &str) -> usize {
    let waypoint_program = waypoint_program.trim();

    let mut distances: [[usize; 6]; 6] = Default::default();
    for from in ['r', 'o', 'y', 'g', 'b', 'v'] {
        for to in ['r', 'o', 'y', 'g', 'b', 'v'] {
            let idx_f = waypoint_2_idx(from);
            let idx_t = waypoint_2_idx(to);
            distances[idx_f][idx_t] = waypoint_dist(from, to);
        }
    }
    let distances = distances;

    let mut res = 0;
    let mut current_waypoint = waypoint_2_idx('r');
    for next_wp in waypoint_program.chars() {
        let next_idx = waypoint_2_idx(next_wp);
        res += distances[current_waypoint][next_idx];
        current_waypoint = next_idx;
    }

    return res;
}

fn part_2_reverse_waypoints(from: char) -> [char; 6] {
    let mut res = [' ', ' ', ' ', ' ', ' ', ' '];
    let ref_str = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];

    for idx in 6..ref_str.len() {
        if ref_str[idx] == from {
            res = [
                ref_str[idx],
                ref_str[idx - 1],
                ref_str[idx - 2],
                ref_str[idx - 3],
                ref_str[idx - 4],
                ref_str[idx - 5],
            ];
            break;
        }
    }

    return res;
}

fn part_2(waypoint_program: &str) -> usize {
    let waypoint_program = waypoint_program.trim();

    let mut count_wp = waypoint_program.len();
    let mut waypoints_available: [usize; 6] = [0; 6];
    for wp in waypoint_program.chars() {
        waypoints_available[waypoint_2_idx(wp)] += 1;
    }

    let mut longest_distances: [[(usize, usize); 6]; 6] = Default::default();
    for from in ['r', 'o', 'y', 'g', 'b', 'v'] {
        let reverse = part_2_reverse_waypoints(from);
        longest_distances[waypoint_2_idx(from)] = [
            (waypoint_dist(from, reverse[0]), waypoint_2_idx(reverse[0])),
            (waypoint_dist(from, reverse[1]), waypoint_2_idx(reverse[1])),
            (waypoint_dist(from, reverse[2]), waypoint_2_idx(reverse[2])),
            (waypoint_dist(from, reverse[3]), waypoint_2_idx(reverse[3])),
            (waypoint_dist(from, reverse[4]), waypoint_2_idx(reverse[4])),
            (waypoint_dist(from, reverse[5]), waypoint_2_idx(reverse[5])),
        ]
    }
    let longest_distances = longest_distances;

    let mut res = 0;
    let mut current_waypoint = waypoint_2_idx('r');
    while count_wp > 0 {
        for (dist, next) in longest_distances[current_waypoint] {
            if waypoints_available[next] > 0 {
                if next == current_waypoint {
                    res += dist * waypoints_available[next];
                    count_wp -= waypoints_available[next];
                    waypoints_available[next] = 0;
                } else {
                    res += dist;
                    waypoints_available[next] -= 1;
                    count_wp -= 1;
                    current_waypoint = next;
                }

                break;
            }
        }
    }

    return res;
}

fn main() {
    println!("Part 1: {0}", part_1(INPUT));
    println!("Part 2: {0}", part_2(INPUT));
    println!("Done.");
}
