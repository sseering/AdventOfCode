const INPUT: &str = include_str!("../input.txt");

#[derive(Debug)]
struct MfcsamReport {
    children: Option<i32>,
    cats: Option<i32>,
    samoyeds: Option<i32>,
    pomeranians: Option<i32>,
    akitas: Option<i32>,
    vizslas: Option<i32>,
    goldfish: Option<i32>,
    trees: Option<i32>,
    cars: Option<i32>,
    perfumes: Option<i32>,
}

impl TryFrom<&str> for MfcsamReport {
    type Error = ();
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut spl = value.split_whitespace();
        if spl.next().ok_or(())? != "Sue" {
            return Err(());
        }
        spl.next().ok_or(())?;

        let mut children: Option<i32> = None;
        let mut cats: Option<i32> = None;
        let mut samoyeds: Option<i32> = None;
        let mut pomeranians: Option<i32> = None;
        let mut akitas: Option<i32> = None;
        let mut vizslas: Option<i32> = None;
        let mut goldfish: Option<i32> = None;
        let mut trees: Option<i32> = None;
        let mut cars: Option<i32> = None;
        let mut perfumes: Option<i32> = None;

        while let Some(label) = spl.next() {
            let num_str = spl.next().ok_or(())?;
            let num: i32 = if num_str.ends_with(',') {
                num_str[..(num_str.len() - 1)].parse().map_err(|_| ())?
            } else {
                num_str.parse().map_err(|_| ())?
            };

            match label {
                "children:" => {
                    children = Some(num);
                }
                "cats:" => {
                    cats = Some(num);
                }
                "samoyeds:" => {
                    samoyeds = Some(num);
                }
                "pomeranians:" => {
                    pomeranians = Some(num);
                }
                "akitas:" => {
                    akitas = Some(num);
                }
                "vizslas:" => {
                    vizslas = Some(num);
                }
                "goldfish:" => {
                    goldfish = Some(num);
                }
                "trees:" => {
                    trees = Some(num);
                }
                "cars:" => {
                    cars = Some(num);
                }
                "perfumes:" => {
                    perfumes = Some(num);
                }
                _ => {
                    return Err(());
                }
            }
        }

        return Ok(MfcsamReport {
            children,
            cats,
            samoyeds,
            pomeranians,
            akitas,
            vizslas,
            goldfish,
            trees,
            cars,
            perfumes,
        });
    }
}

impl MfcsamReport {
    fn matches_part_1(&self) -> bool {
        if let Some(v) = self.children {
            if v != 3 {
                return false;
            }
        }
        if let Some(v) = self.cats {
            if v != 7 {
                return false;
            }
        }
        if let Some(v) = self.samoyeds {
            if v != 2 {
                return false;
            }
        }
        if let Some(v) = self.pomeranians {
            if v != 3 {
                return false;
            }
        }
        if let Some(v) = self.akitas {
            if v != 0 {
                return false;
            }
        }
        if let Some(v) = self.vizslas {
            if v != 0 {
                return false;
            }
        }
        if let Some(v) = self.goldfish {
            if v != 5 {
                return false;
            }
        }
        if let Some(v) = self.trees {
            if v != 3 {
                return false;
            }
        }
        if let Some(v) = self.cars {
            if v != 2 {
                return false;
            }
        }
        if let Some(v) = self.perfumes {
            if v != 1 {
                return false;
            }
        }
        return true;
    }

    fn matches_part_2(&self) -> bool {
        if let Some(v) = self.children {
            if v != 3 {
                return false;
            }
        }
        if let Some(v) = self.cats {
            if v <= 7 {
                return false;
            }
        }
        if let Some(v) = self.samoyeds {
            if v != 2 {
                return false;
            }
        }
        if let Some(v) = self.pomeranians {
            if v >= 3 {
                return false;
            }
        }
        if let Some(v) = self.akitas {
            if v != 0 {
                return false;
            }
        }
        if let Some(v) = self.vizslas {
            if v != 0 {
                return false;
            }
        }
        if let Some(v) = self.goldfish {
            if v >= 5 {
                return false;
            }
        }
        if let Some(v) = self.trees {
            if v <= 3 {
                return false;
            }
        }
        if let Some(v) = self.cars {
            if v != 2 {
                return false;
            }
        }
        if let Some(v) = self.perfumes {
            if v != 1 {
                return false;
            }
        }
        return true;
    }
}

fn parse(input: &str) -> Result<Vec<MfcsamReport>, ()> {
    let mut res = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        res.push(MfcsamReport::try_from(line)?);
    }

    return Ok(res);
}

fn part_12(aunts: &Vec<MfcsamReport>) {
    for (idx, aunt) in aunts.iter().enumerate() {
        if aunt.matches_part_1() {
            println!("Part 1: Aunt {0}", idx + 1);
        }
        if aunt.matches_part_2() {
            println!("Part 2: Aunt {0}", idx + 1);
        }
    }
}

fn main() {
    if let Ok(inp) = parse(INPUT) {
        part_12(&inp);
    }

    println!("Done.");
}
