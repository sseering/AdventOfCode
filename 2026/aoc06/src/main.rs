use std::collections::{HashMap, HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &'static str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_a() {
        let adj = parse(TEST_INPUT);
        assert!(adj.is_some());
        let adj = adj.unwrap();
        assert_eq!(part_1(&adj), Some(6));
    }

    #[test]
    fn test_b() {
        let adj = parse(TEST_INPUT);
        assert!(adj.is_some());
        let adj = adj.unwrap();
        assert_eq!(adj.taxi_cab_distance(1, 2), Some(3));
        assert_eq!(adj.taxi_cab_distance(2, 1), Some(3));

        assert_eq!(adj.taxi_cab_distance(1, 3), Some(1));
        assert_eq!(adj.taxi_cab_distance(3, 1), Some(1));

        assert_eq!(adj.taxi_cab_distance(2, 3), Some(4));
        assert_eq!(adj.taxi_cab_distance(3, 2), Some(4));

        assert_eq!(adj.taxi_cab_distance(1, 7), Some(3));
        assert_eq!(adj.taxi_cab_distance(2, 7), Some(2));
        assert_eq!(adj.taxi_cab_distance(3, 7), Some(2));
    }

    #[test]
    fn test_c() {
        let adj = parse(TEST_INPUT);
        assert!(adj.is_some());
        let adj = adj.unwrap();
        assert_eq!(
            part_2(
                &adj,
                7,
                Coord2d { x: 11, y: 20 },
                Coord2d { x: 10, y: 22 },
                Coord2d { x: 12, y: 20 }
            ),
            Some(Coord2d { x: 12, y: 22 })
        );
    }
}

#[derive(Debug)]
struct Neighbors {
    count: usize,
    indices: [usize; 4],
}

impl Neighbors {
    fn new() -> Self {
        Self {
            count: 0,
            indices: [0, 0, 0, 0],
        }
    }

    fn push(&mut self, new: usize) {
        if self.count >= 4 {
            panic!();
        }
        self.indices[self.count] = new;
        self.count += 1;
    }

    fn contains(&self, needle: usize) -> bool {
        if self.count > 0 && self.indices[0] == needle {
            return true;
        }
        if self.count > 1 && self.indices[1] == needle {
            return true;
        }
        if self.count > 2 && self.indices[2] == needle {
            return true;
        }
        if self.count > 3 && self.indices[3] == needle {
            return true;
        }
        return false;
    }
}

#[derive(Debug)]
struct AdjacancyMatrix {
    max_idx: usize,
    adj: Vec<Neighbors>,
    light_id_2_idx: HashMap<usize, usize>,
}

impl AdjacancyMatrix {
    fn new() -> Self {
        const INITIAL_SIZE: usize = 12;
        // const INITIAL_SIZE: usize = 2500;
        let mut adj: Vec<Neighbors> = Vec::with_capacity(INITIAL_SIZE);
        for _ in 0..INITIAL_SIZE {
            adj.push(Neighbors::new());
        }

        Self {
            adj,
            max_idx: 0,
            light_id_2_idx: HashMap::new(),
        }
    }

    fn get_idx(&mut self, light_id: usize) -> usize {
        let next_idx = self.light_id_2_idx.len();
        let res = *self.light_id_2_idx.entry(light_id).or_insert(next_idx);
        // eprintln!("assigned idx {0} to id {1}", res, light_id);
        self.max_idx = self.max_idx.max(res);
        return res;
    }

    fn get_idx_ro(&self, light_id: usize) -> usize {
        return *self.light_id_2_idx.get(&light_id).unwrap();
    }

    fn get_light_id_from_idx(&self, idx_to_find: usize) -> Option<usize> {
        for (light_id, idx) in &self.light_id_2_idx {
            if *idx == idx_to_find {
                return Some(*light_id);
            }
        }

        return None;
    }

    fn mark_as_adjacient(&mut self, light_id_a: usize, light_id_b: usize) {
        let idx_a = self.get_idx(light_id_a);
        let idx_b = self.get_idx(light_id_b);

        let adjl = self.adj.len();
        let size_check = idx_a.max(idx_b);
        if size_check >= adjl {
            const ARBITRARY_GROW_SIZE: usize = 8;
            let missing = (size_check - adjl + 1).max(ARBITRARY_GROW_SIZE);
            for _ in 0..missing {
                self.adj.push(Neighbors::new());
            }
        }

        if !self.adj[idx_a].contains(idx_b) {
            self.adj[idx_a].push(idx_b);
            self.adj[idx_b].push(idx_a);
        }
    }

    fn taxi_cab_distance(&self, light_id_a: usize, light_id_b: usize) -> Option<usize> {
        // using breadth first search to find the distance between lights on the grid
        let idx_a = self.get_idx_ro(light_id_a);
        let idx_b = self.get_idx_ro(light_id_b);

        let mut q: VecDeque<(usize, usize)> = VecDeque::new();
        let mut done: HashSet<usize> = HashSet::new();
        q.push_back((idx_a, 0));
        done.insert(idx_a);

        while let Some((walk, dist)) = q.pop_front() {
            let neigh_count = self.adj[walk].count;
            for ni in 0..neigh_count {
                let neighbor = self.adj[walk].indices[ni];
                let new_dist = dist + 1;

                if neighbor == idx_b {
                    return Some(new_dist);
                }

                if done.contains(&neighbor) {
                    continue;
                }

                q.push_back((neighbor, new_dist));
                done.insert(neighbor);
            }
        }

        return None;
    }
}

fn parse(instruction_manual: &str) -> Option<AdjacancyMatrix> {
    let mut adj = AdjacancyMatrix::new();

    for line in instruction_manual.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut spl = line.split('-');
        let id_a: usize = spl.next()?.parse().ok()?;
        let spl2 = spl.next()?.split(',');
        if spl.next().is_some() {
            return None;
        }

        for id_b in spl2 {
            let id_b: usize = id_b.parse().ok()?;
            adj.mark_as_adjacient(id_a, id_b);
        }
    }

    // eprintln!("max_idx {0}", adj.max_idx);
    let mut histogram: HashMap<usize, usize> = HashMap::new();
    for idx in 0..=adj.max_idx {
        histogram
            .entry(adj.adj[idx].count)
            .and_modify(|v| *v = *v + 1)
            .or_insert(1);
    }
    // eprintln!("count neighs histogram {0:?}", histogram);
    // eprintln!(
    //     "histogram.values().sum() {0}",
    //     histogram.values().sum::<usize>()
    // );

    return Some(adj);
}

fn part_1(adj: &AdjacancyMatrix) -> Option<usize> {
    const UNKNOWN: usize = usize::MAX;
    let depthl = adj.max_idx + 1;
    // eprintln!("depthl {0}", depthl);
    let mut depths: Vec<usize> = vec![UNKNOWN; depthl];

    for idx in 0..depthl {
        if adj.adj[idx].count == 2 || adj.adj[idx].count == 3 {
            depths[idx] = 1;
        }
    }

    let mut saw_change = true;
    while saw_change {
        saw_change = false;
        for idx in 0..depthl {
            let mut outermost_neighbor = UNKNOWN;
            let neigh_count = adj.adj[idx].count;
            for ni in 0..neigh_count {
                let neigh_idx = adj.adj[idx].indices[ni];
                outermost_neighbor = outermost_neighbor.min(depths[neigh_idx]);
            }

            if outermost_neighbor != UNKNOWN {
                let my_depth = depths[idx];
                let new_depth = outermost_neighbor + 1;
                if my_depth > new_depth {
                    depths[idx] = new_depth;
                    saw_change = true;
                }
            }
        }
    }
    let mut max_depth_seen: usize = usize::MIN;
    let mut max_depth_idx: usize = 0;
    for (idx, depth) in depths.iter().enumerate() {
        if *depth > max_depth_seen {
            max_depth_seen = *depth;
            max_depth_idx = idx;
        }
    }

    // let mut histogram: HashMap<usize, usize> = HashMap::new();
    // for d in depths {
    //     histogram.entry(d).and_modify(|v| *v = *v + 1).or_insert(1);
    // }
    // let mut hist_vec: Vec<(usize, usize)> = histogram.into_iter().collect();
    // hist_vec.sort_unstable_by_key(|pair| pair.0);
    // let mut cmp = 40;
    // for (depth, freq) in hist_vec {
    //     eprintln!("depth {0:>5} freq {1:>5} cmp {2:>5}", depth, freq, cmp * 4);
    //     cmp -= 2;
    // }
    // eprintln!("depth histogram {0:?}", histogram);

    return adj.get_light_id_from_idx(max_depth_idx);
}

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
struct Coord2d {
    x: isize,
    y: isize,
}

impl Coord2d {
    fn neighs(&self) -> [Self; 4] {
        [
            Self {
                x: self.x - 1,
                y: self.y,
            },
            Self {
                x: self.x + 1,
                y: self.y,
            },
            Self {
                x: self.x,
                y: self.y - 1,
            },
            Self {
                x: self.x,
                y: self.y + 1,
            },
        ]
    }
}

fn get_coords_of_dist(origin: Coord2d, target_dist: usize) -> HashSet<Coord2d> {
    // Get all coords that are exactly target_dist away from origin measured by taxi cab distance.
    // Using breadt first search.

    let mut res = HashSet::new();
    let mut q: VecDeque<(Coord2d, usize)> = VecDeque::new();
    let mut done: HashSet<Coord2d> = HashSet::new();
    q.push_back((origin, 0));
    done.insert(origin);

    while let Some((walk, dist)) = q.pop_front() {
        for neighbor in walk.neighs() {
            let new_dist = dist + 1;
            if new_dist > target_dist + 3 {
                continue;
            }

            if done.contains(&neighbor) {
                continue;
            }

            if new_dist == target_dist {
                res.insert(neighbor);
            }

            q.push_back((neighbor, new_dist));
            done.insert(neighbor);
        }
    }

    return res;
}

fn part_2(
    adj: &AdjacancyMatrix,
    light_id_to_position: usize,
    light_1_coord: Coord2d,
    light_2_coord: Coord2d,
    light_3_coord: Coord2d,
) -> Option<Coord2d> {
    // This code for part 2 can give more than 1 answer.
    // It works by triangualting via overlapping 3 circles.
    // This correcet answer must neccesarily lay on the 3 circles.
    // So this method is neccessary but not sufficient.
    // Because we work with manahttan distances there can be a few more points that also lay on all 3 circles but are not the expected answer.
    // This is good enough for now.

    let dist_1 = adj.taxi_cab_distance(1, light_id_to_position)?;
    let dist_2 = adj.taxi_cab_distance(2, light_id_to_position)?;
    let dist_3 = adj.taxi_cab_distance(3, light_id_to_position)?;
    eprintln!("dist_1 {0}", dist_1);
    eprintln!("dist_2 {0}", dist_2);
    eprintln!("dist_3 {0}", dist_3);

    let coord_1 = get_coords_of_dist(light_1_coord, dist_1);
    let coord_2 = get_coords_of_dist(light_2_coord, dist_2);
    let coord_3 = get_coords_of_dist(light_3_coord, dist_3);

    eprintln!("coord_1 len {0}", coord_1.len());
    eprintln!("coord_2 len {0}", coord_2.len());
    eprintln!("coord_3 len {0}", coord_3.len());

    let inters: HashSet<Coord2d> = coord_1.intersection(&coord_2).cloned().collect();
    eprintln!("after 1 intersection len {0}", inters.len());
    eprintln!("after 1 intersection {0:?}", inters);
    let inters: HashSet<Coord2d> = inters.intersection(&coord_3).cloned().collect();
    eprintln!("after 2 intersection len {0}", inters.len());
    eprintln!("after 2 intersection {0:?}", inters);

    // let mut inters = inters.intersection(&coord_3);
    // let res = *inters.next()?;
    // if inters.next().is_some() {
    //     eprintln!("too many");
    //     return None;
    // }
    // return Some(res);

    return inters.iter().cloned().next();
}

fn main() {
    if let Some(adj) = parse(INPUT) {
        println!("Part 1: {0:?}", part_1(&adj));
        println!(
            "Part 2: {0:?}",
            part_2(
                &adj,
                2026,
                Coord2d { x: 47, y: 30 },
                Coord2d { x: 29, y: 59 },
                Coord2d { x: 56, y: 35 }
            )
        );
    }
    println!("Done.");
}
