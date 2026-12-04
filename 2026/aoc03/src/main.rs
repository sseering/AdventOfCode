use std::{
    collections::HashSet,
    ops::{Add, Sub},
};

const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_A: &'static str = "
#...#
.....
.....
.....
#...#
";

    const TEST_INPUT_B: &'static str = "
.#..#
.....
.....
.#..#
.....
";

    const TEST_INPUT_C: &'static str = "
.....
.....
.##..
.##..
.....
";

    const TEST_INPUT_D: &'static str = "
#.###
.##.#
##.##
.#.#.
.##.#
";

    const TEST_INPUT_E: &'static str = "
#..#
.##.
.##.
#..#
";

    const TEST_INPUT_F: &'static str = "
#...#
.....
..#.#
.....
#.#.#
";

    const TEST_INPUT_G: &'static str = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const TEST_INPUT_H: &'static str = "
.##..
.##.#
.....
#.##.
..##.
";

    const TEST_INPUT_I: &'static str = "
#.#.#
.....
#.#.#
.....
#.#.#
";

    const TEST_INPUT_J: &'static str = "
#####
#####
#####
#####
#####
";

    const TEST_INPUT_AA: &'static str = "
#...#
.....
.....
.....
#...#
";

    const TEST_INPUT_AB: &'static str = "
.#...
....#
.....
#....
...#.
";

    const TEST_INPUT_AC: &'static str = "
..#..
.....
#...#
.....
..#..
";

    const TEST_INPUT_AD: &'static str = "
....#..
.......
#......
.......
......#
.......
..#....
";

    const TEST_INPUT_AE: &'static str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const TEST_INPUT_AF: &'static str = "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const TEST_INPUT_AG: &'static str = "
#.###
.##.#
##.##
.#.#.
.##.#
";

    const TEST_INPUT_AH: &'static str = "
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn test_a() {
        assert_eq!(part_1(TEST_INPUT_A), Some(1));
    }

    #[test]
    fn test_b() {
        assert_eq!(part_1(TEST_INPUT_B), Some(1));
    }

    #[test]
    fn test_c() {
        assert_eq!(part_1(TEST_INPUT_C), Some(1));
    }

    #[test]
    fn test_d() {
        assert_eq!(part_1(TEST_INPUT_D), Some(1));
    }

    #[test]
    fn test_e() {
        assert_eq!(part_1(TEST_INPUT_E), Some(2));
    }

    #[test]
    fn test_f() {
        assert_eq!(part_1(TEST_INPUT_F), Some(2));
    }

    #[test]
    fn test_g() {
        assert_eq!(part_1(TEST_INPUT_G), Some(2));
    }

    #[test]
    fn test_h() {
        assert_eq!(part_1(TEST_INPUT_H), Some(2));
    }

    #[test]
    fn test_i() {
        assert_eq!(part_1(TEST_INPUT_I), Some(5));
    }

    #[test]
    fn test_j() {
        assert_eq!(part_1(TEST_INPUT_J), Some(30));
    }

    #[test]
    fn test_aa() {
        assert_eq!(part_2(TEST_INPUT_AA), Some(1));
    }

    #[test]
    fn test_ab() {
        assert_eq!(part_2(TEST_INPUT_AB), Some(1));
    }

    #[test]
    fn test_ac() {
        assert_eq!(part_2(TEST_INPUT_AC), Some(1));
    }

    #[test]
    fn test_ad() {
        assert_eq!(part_2(TEST_INPUT_AD), Some(1));
    }

    #[test]
    fn test_ae() {
        assert_eq!(part_2(TEST_INPUT_AE), Some(6));
    }

    #[test]
    fn test_af() {
        assert_eq!(part_2(TEST_INPUT_AF), Some(6));
    }

    #[test]
    fn test_ag() {
        assert_eq!(part_2(TEST_INPUT_AG), Some(5));
    }

    #[test]
    fn test_ah() {
        assert_eq!(part_2(TEST_INPUT_AH), Some(196));
    }
}

struct Combinations2Iter<'a, T>
where
    T: Copy + Clone,
{
    a_idx: usize,
    b_idx: usize,
    plen: usize,
    payload: &'a Vec<T>,
}

impl<'a, T> Combinations2Iter<'a, T>
where
    T: Copy + Clone,
{
    fn new(payload: &'a Vec<T>) -> Self {
        Self {
            a_idx: 0,
            b_idx: 0,
            plen: payload.len(),
            payload,
        }
    }
}

impl<'a, T> Iterator for Combinations2Iter<'a, T>
where
    T: Copy + Clone,
{
    type Item = (T, T);

    fn next(&mut self) -> Option<Self::Item> {
        // I considered using .combiantions() from the itertools crate instead of this.
        // But that function returns Vec`s which can't be destrucured.
        // Which makes the syntax ugly.
        // So I roll my own.

        self.b_idx += 1;

        if self.b_idx < self.plen {
            return Some((self.payload[self.a_idx], self.payload[self.b_idx]));
        }

        self.a_idx += 1;
        self.b_idx = self.a_idx + 1;

        if self.b_idx < self.plen {
            return Some((self.payload[self.a_idx], self.payload[self.b_idx]));
        }

        return None;
    }
}

fn part_1_parse(forest_map: &str) -> Option<(Vec<Vec<bool>>, Vec<Vec<usize>>)> {
    let forest_map = forest_map.trim();
    let mut lines = forest_map.lines();

    let mut tree_pos: Vec<Vec<bool>> = Vec::new();
    let mut tree_indices: Vec<Vec<usize>> = Vec::new();

    let fst = lines.next()?.trim();
    let width = fst.len();
    let mut tp: Vec<bool> = Vec::with_capacity(width);
    let mut ti: Vec<usize> = Vec::with_capacity(width);
    for (idx, c) in fst.chars().enumerate() {
        match c {
            '.' => {
                tp.push(false);
            }
            '#' => {
                tp.push(true);
                ti.push(idx);
            }
            _ => {
                return None;
            }
        }
    }
    tree_pos.push(tp);
    tree_indices.push(ti);

    for line in lines {
        let line = line.trim();

        if line.len() != width {
            return None;
        }

        let mut tp: Vec<bool> = Vec::with_capacity(width);
        let mut ti: Vec<usize> = Vec::with_capacity(width);
        for (idx, c) in line.chars().enumerate() {
            match c {
                '.' => {
                    tp.push(false);
                }
                '#' => {
                    tp.push(true);
                    ti.push(idx);
                }
                _ => {
                    return None;
                }
            }
        }
        tree_pos.push(tp);
        tree_indices.push(ti);
    }

    return Some((tree_pos, tree_indices));
}

fn part_1(forest_map: &str) -> Option<usize> {
    let (tree_pos, tree_indices) = part_1_parse(forest_map)?;

    let mut res = 0;
    let height = tree_pos.len();
    for row_idx in 0..(height - 1) {
        for (left, right) in Combinations2Iter::new(&tree_indices[row_idx]) {
            let d = right - left;
            let row2_idx = row_idx + d;
            if row2_idx < height && tree_pos[row2_idx][left] && tree_pos[row2_idx][right] {
                res += 1;
            }
        }
    }

    return Some(res);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Coord2d {
    row: isize,
    col: isize,
}

impl Coord2d {
    fn new(row: usize, col: usize) -> Self {
        Self {
            row: row as isize,
            col: col as isize,
        }
    }

    fn rotate90(&mut self) {
        let r = self.col;
        let c = -self.row;
        self.row = r;
        self.col = c;
    }

    fn three_points_are_clockwise(a: Self, b: Self, c: Self) -> bool {
        let orientation = ((b.col - a.col) * (c.row - b.row)) - ((b.row - a.row) * (c.col - b.col));

        // if orientation == 0 {
        //     println!("Collinear");
        // } else if orientation > 0 {
        //     println!("Clockwise");
        // } else {
        //     println!("CounterClockwise");
        // }

        return orientation > 0;
    }

    fn has_tree(&self, width: usize, height: usize, forest: &Vec<Vec<bool>>) -> bool {
        if self.row < 0 || self.col < 0 {
            return false;
        }
        let r = self.row as usize;
        let c = self.col as usize;
        if r >= height || c >= width {
            return false;
        }

        return forest[r][c];
    }

    fn sort4(a: Self, b: Self, c: Self, d: Self) -> (Self, Self, Self) {
        if a > b {
            if b > c {
                if d > b {
                    if d > a {
                        return (d, a, b);
                    } else {
                        return (a, d, b);
                    }
                } else {
                    if d > c {
                        return (a, b, d);
                    } else {
                        return (a, b, c);
                    }
                }
            } else {
                if a > c {
                    if d > c {
                        if d > a {
                            return (d, a, c);
                        } else {
                            return (a, d, c);
                        }
                    } else {
                        if d > b {
                            return (a, c, d);
                        } else {
                            return (a, c, b);
                        }
                    }
                } else {
                    if d > a {
                        if d > c {
                            return (d, c, a);
                        } else {
                            return (c, d, a);
                        }
                    } else {
                        if d > b {
                            return (c, a, d);
                        } else {
                            return (c, a, b);
                        }
                    }
                }
            }
        } else {
            if a > c {
                if d > a {
                    if d > b {
                        return (d, b, a);
                    } else {
                        return (b, d, a);
                    }
                } else {
                    if d > c {
                        return (b, a, d);
                    } else {
                        return (b, a, c);
                    }
                }
            } else {
                if b > c {
                    if d > c {
                        if d > b {
                            return (d, b, c);
                        } else {
                            return (b, d, c);
                        }
                    } else {
                        if d > a {
                            return (b, c, d);
                        } else {
                            return (b, c, a);
                        }
                    }
                } else {
                    if d > b {
                        if d > c {
                            return (d, c, b);
                        } else {
                            return (c, d, b);
                        }
                    } else {
                        if d > a {
                            return (c, b, d);
                        } else {
                            return (c, b, a);
                        }
                    }
                }
            }
        }
    }

    //     if a > b {
    //         if b > c {
    //             if d > b {
    //                 if d > a {
    //                     return (d, a, b, c);
    //                 } else {
    //                     return (a, d, b, c);
    //                 }
    //             } else {
    //                 if d > c {
    //                     return (a, b, d, c);
    //                 } else {
    //                     return (a, b, c, d);
    //                 }
    //             }
    //         } else {
    //             if a > c {
    //                 if d > c {
    //                     if d > a {
    //                         return (d, a, c, b);
    //                     } else {
    //                         return (a, d, c, b);
    //                     }
    //                 } else {
    //                     if d > b {
    //                         return (a, c, d, b);
    //                     } else {
    //                         return (a, c, b, d);
    //                     }
    //                 }
    //             } else {
    //                 if d > a {
    //                     if d > c {
    //                         return (d, c, a, b);
    //                     } else {
    //                         return (c, d, a, b);
    //                     }
    //                 } else {
    //                     if d > b {
    //                         return (c, a, d, b);
    //                     } else {
    //                         return (c, a, b, d);
    //                     }
    //                 }
    //             }
    //         }
    //     } else {
    //         if a > c {
    //             if d > a {
    //                 if d > b {
    //                     return (d, b, a, c);
    //                 } else {
    //                     return (b, d, a, c);
    //                 }
    //             } else {
    //                 if d > c {
    //                     return (b, a, d, c);
    //                 } else {
    //                     return (b, a, c, d);
    //                 }
    //             }
    //         } else {
    //             if b > c {
    //                 if d > c {
    //                     if d > b {
    //                         return (d, b, c, a);
    //                     } else {
    //                         return (b, d, c, a);
    //                     }
    //                 } else {
    //                     if d > a {
    //                         return (b, c, d, a);
    //                     } else {
    //                         return (b, c, a, d);
    //                     }
    //                 }
    //             } else {
    //                 if d > b {
    //                     if d > c {
    //                         return (d, c, b, a);
    //                     } else {
    //                         return (c, d, b, a);
    //                     }
    //                 } else {
    //                     if d > a {
    //                         return (c, b, d, a);
    //                     } else {
    //                         return (c, b, a, d);
    //                     }
    //                 }
    //             }
    //         }
    //     }
    // }
}

impl Add for Coord2d {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

impl Sub for Coord2d {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row - rhs.row,
            col: self.col - rhs.col,
        }
    }
}

fn part_2_parse(forest_map: &str) -> Option<(usize, Vec<Vec<bool>>, Vec<Coord2d>)> {
    let forest_map = forest_map.trim();
    let mut lines = forest_map.lines();

    let mut tree_pos: Vec<Vec<bool>> = Vec::new();
    let mut tree_coords: Vec<Coord2d> = Vec::new();

    let fst = lines.next()?.trim();
    let width = fst.len();
    let mut tp: Vec<bool> = Vec::with_capacity(width);
    for (idx, c) in fst.chars().enumerate() {
        match c {
            '.' => {
                tp.push(false);
            }
            '#' => {
                tp.push(true);
                tree_coords.push(Coord2d::new(0, idx));
            }
            _ => {
                return None;
            }
        }
    }
    tree_pos.push(tp);

    for (row_idx_m1, line) in lines.enumerate() {
        let line = line.trim();

        if line.len() != width {
            return None;
        }

        let mut tp: Vec<bool> = Vec::with_capacity(width);
        for (col_idx, c) in line.chars().enumerate() {
            match c {
                '.' => {
                    tp.push(false);
                }
                '#' => {
                    tp.push(true);
                    tree_coords.push(Coord2d::new(row_idx_m1 + 1, col_idx));
                }
                _ => {
                    return None;
                }
            }
        }
        tree_pos.push(tp);
    }

    return Some((width, tree_pos, tree_coords));
}

fn part_2_worse(forest_map: &str) -> Option<usize> {
    let (width, tree_pos, tree_coords) = part_2_parse(forest_map)?;

    let height = tree_pos.len();
    let mut res = 0;
    let mut seen: HashSet<(Coord2d, Coord2d, Coord2d)> = HashSet::new();
    for (point_a, point_b) in Combinations2Iter::new(&tree_coords) {
        let mut diff = point_b - point_a;
        diff.rotate90();
        let possible_c = point_a + diff;
        if !possible_c.has_tree(width, height, &tree_pos) {
            continue;
        }
        let possible_d = point_b + diff;
        if !possible_d.has_tree(width, height, &tree_pos) {
            continue;
        }

        let seen_check = Coord2d::sort4(point_a, point_b, possible_c, possible_d);
        if seen.contains(&seen_check) {
            continue;
        }
        seen.insert(seen_check);

        res += 1;
    }

    return Some(res);
}

fn part_2(forest_map: &str) -> Option<usize> {
    let (width, tree_pos, tree_coords) = part_2_parse(forest_map)?;

    let height = tree_pos.len();
    let mut res = 0;
    for (point_a, point_b) in Combinations2Iter::new(&tree_coords) {
        let mut diff = point_b - point_a;
        diff.rotate90();
        let possible_c = point_a + diff;
        if !Coord2d::three_points_are_clockwise(point_a, point_b, possible_c) {
            continue;
        }
        if !possible_c.has_tree(width, height, &tree_pos) {
            continue;
        }
        let possible_d = point_b + diff;
        if !possible_d.has_tree(width, height, &tree_pos) {
            continue;
        }

        res += 1;
    }

    return Some(res / 2);
}

fn main() {
    println!("Part 1: {0:?}", part_1(INPUT));
    println!("Part 2: {0:?}", part_2(INPUT));
    println!("Part worse 2: {0:?}", part_2_worse(INPUT));

    println!("Done.");
}
