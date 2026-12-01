const INPUT: &str = include_str!("../input.txt");

fn parse_numbers(input: &str) -> Option<Vec<usize>> {
    let res: Vec<usize> = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().ok())
        .collect::<Option<_>>()?;

    return Some(res);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2";

    #[test]
    fn test_a() {
        assert_eq!(
            parse_numbers(TEST_INPUT),
            Some(vec![2, 3, 0, 3, 10, 11, 12, 1, 1, 0, 1, 99, 2, 1, 1, 2])
        );
    }

    #[test]
    fn test_b() {
        let nums = parse_numbers(TEST_INPUT);
        assert!(nums.is_some());
        let nums = nums.unwrap();

        assert_eq!(
            parse_tree(&nums),
            Some(LicenseTree {
                children: vec![
                    Box::new(LicenseTree {
                        children: Vec::new(),
                        metadata_entries: vec![10, 11, 12]
                    }),
                    Box::new(LicenseTree {
                        children: vec![Box::new(LicenseTree {
                            children: Vec::new(),
                            metadata_entries: vec![99]
                        })],
                        metadata_entries: vec![2]
                    })
                ],
                metadata_entries: vec![1, 1, 2]
            })
        );
    }

    #[test]
    fn test_c() {
        let nums = parse_numbers(TEST_INPUT);
        assert!(nums.is_some());
        let nums = nums.unwrap();
        let tree = parse_tree(&nums);
        assert!(tree.is_some());
        let tree = tree.unwrap();

        assert_eq!(tree.part_1(), 138);
    }

    #[test]
    fn test_d() {
        let nums = parse_numbers(TEST_INPUT);
        assert!(nums.is_some());
        let nums = nums.unwrap();
        let tree = parse_tree(&nums);
        assert!(tree.is_some());
        let tree = tree.unwrap();

        assert_eq!(tree.part_2(), 66);
    }
}

#[derive(PartialEq, Eq, Debug)]
struct LicenseTree {
    children: Vec<Box<LicenseTree>>,
    metadata_entries: Vec<usize>,
}

impl LicenseTree {
    fn part_1(&self) -> usize {
        return self.children.iter().map(|c| c.part_1()).sum::<usize>()
            + self.metadata_entries.iter().sum::<usize>();
    }

    fn part_2(&self) -> usize {
        if self.children.len() == 0 {
            return self.metadata_entries.iter().sum::<usize>();
        }

        let mut res = 0;

        for &idx in &self.metadata_entries {
            if idx == 0 {
                continue;
            }

            let idx = idx - 1;
            if idx >= self.children.len() {
                continue;
            }

            res += self.children[idx].part_2();
        }

        return res;
    }

    fn graphviz(&self, idx_ctr: &mut usize) -> String {
        let this_node_name = format!("N{0}", idx_ctr);
        *idx_ctr = *idx_ctr + 1;

        let children_node_names: Vec<String> =
            self.children.iter().map(|c| c.graphviz(idx_ctr)).collect();

        for cnn in children_node_names {
            println!("{0} -> {1};", this_node_name, cnn);
        }

        return this_node_name;
    }
}

fn parse_tree(license_file: &Vec<usize>) -> Option<LicenseTree> {
    let mut license_file = license_file.iter();

    return parse_tree_recursive(&mut license_file);
}

fn parse_tree_recursive<'a, I: std::iter::Iterator<Item = &'a usize>>(
    license_file: &mut I,
) -> Option<LicenseTree> {
    let num_child_nodes: usize = *license_file.next()?;
    let num_metadata_entries: usize = *license_file.next()?;

    let mut curent = LicenseTree {
        children: Vec::with_capacity(num_child_nodes),
        metadata_entries: Vec::with_capacity(num_metadata_entries),
    };

    for _ in 0..num_child_nodes {
        let child = parse_tree_recursive(license_file)?;
        curent.children.push(Box::new(child));
    }
    for _ in 0..num_metadata_entries {
        let metadata_entry: usize = *license_file.next()?;
        curent.metadata_entries.push(metadata_entry);
    }

    return Some(curent);
}

fn main() {
    if let Some(nums) = parse_numbers(INPUT) {
        if let Some(tree) = parse_tree(&nums) {
            println!("Part 1: {0}", tree.part_1());
            println!("Part 2: {0}", tree.part_2());

            let mut node_idx_ctr: usize = 0;
            tree.graphviz(&mut node_idx_ctr);
        }
    }

    println!("Done.");
}
