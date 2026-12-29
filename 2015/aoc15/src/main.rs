const INPUT: &str = include_str!("../input.txt");

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "
Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3
";

    #[test]
    fn test_a() {
        assert_eq!(
            parse(TEST_INPUT),
            Some(vec![
                Ingredient {
                    capcity: -1,
                    durability: -2,
                    flavor: 6,
                    texture: 3,
                    calories: 8
                },
                Ingredient {
                    capcity: 2,
                    durability: 3,
                    flavor: -2,
                    texture: -1,
                    calories: 3
                }
            ])
        );
    }

    #[test]
    fn test_b() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_some());
        let inp = inp.unwrap();
        assert_eq!(total_score(&inp, vec![44, 56]), 62842880);
    }

    #[test]
    fn test_c() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_some());
        let inp = inp.unwrap();
        assert_eq!(part_1(&inp), 62842880);
    }

    #[test]
    fn test_d() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_some());
        let inp = inp.unwrap();
        assert_eq!(total_score(&inp, vec![40, 60]), 57600000);
        assert_eq!(inp[0].calories * 40 + inp[1].calories * 60, 500);
    }

    #[test]
    fn test_e() {
        let inp = parse(TEST_INPUT);
        assert!(inp.is_some());
        let inp = inp.unwrap();
        assert_eq!(part_2(&inp), 57600000);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Ingredient {
    capcity: i32,
    durability: i32,
    flavor: i32,
    texture: i32,
    calories: i32,
}

impl TryFrom<Vec<&str>> for Ingredient {
    type Error = ();
    fn try_from(value: Vec<&str>) -> Result<Self, Self::Error> {
        if value.len() != 11 {
            return Err(());
        }
        let s = value[2];
        let capcity: i32 = s[0..(s.len() - 1)].parse().map_err(|_| ())?;
        let s = value[4];
        let durability: i32 = s[0..(s.len() - 1)].parse().map_err(|_| ())?;
        let s = value[6];
        let flavor: i32 = s[0..(s.len() - 1)].parse().map_err(|_| ())?;
        let s = value[8];
        let texture: i32 = s[0..(s.len() - 1)].parse().map_err(|_| ())?;
        let s = value[10];
        let calories: i32 = s.parse().map_err(|_| ())?;

        Ok(Self {
            capcity,
            durability,
            flavor,
            texture,
            calories,
        })
    }
}

fn parse(input: &str) -> Option<Vec<Ingredient>> {
    let mut res = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let spl: Vec<&str> = line.split_whitespace().collect();
        res.push(Ingredient::try_from(spl).ok()?);
    }

    return Some(res);
}

fn total_score(ingredients: &Vec<Ingredient>, ammounts: Vec<i32>) -> i32 {
    let mut capcity_score = 0;
    let mut durability_score = 0;
    let mut flavor_score = 0;
    let mut texture_score = 0;

    for (ing, amm) in ingredients.iter().zip(ammounts) {
        capcity_score += ing.capcity * amm;
        durability_score += ing.durability * amm;
        flavor_score += ing.flavor * amm;
        texture_score += ing.texture * amm;
    }

    let res =
        0.max(capcity_score) * 0.max(durability_score) * 0.max(flavor_score) * 0.max(texture_score);

    return res;
}

fn iterate_ammounts_recursive(
    ingredients: &Vec<Ingredient>,
    ammount_idx: usize,
    num_ammounts_m_1: usize,
    ammounts: Vec<i32>,
    max_res: &mut i32,
    count_calories: bool,
) {
    let mut ammounts = ammounts;
    let sum_so_far: i32 = ammounts[0..ammount_idx].iter().sum();
    let max_allowed = 100 - sum_so_far;

    if ammount_idx == num_ammounts_m_1 {
        ammounts[ammount_idx] = max_allowed;
        if count_calories {
            let cals: i32 = ingredients
                .iter()
                .zip(ammounts.iter())
                .map(|(i, a)| i.calories * a)
                .sum();
            if cals != 500 {
                return;
            }
        }
        let res = total_score(ingredients, ammounts);
        *max_res = res.max(*max_res);
        return;
    }

    for val in 0..=max_allowed {
        ammounts[ammount_idx] = val;
        iterate_ammounts_recursive(
            ingredients,
            ammount_idx + 1,
            num_ammounts_m_1,
            ammounts.clone(),
            max_res,
            count_calories,
        );
    }
}

fn part_1(ingredients: &Vec<Ingredient>) -> i32 {
    let mut res = 0;
    let num_ammounts = ingredients.len();
    let ammounts: Vec<i32> = vec![0; num_ammounts];
    iterate_ammounts_recursive(ingredients, 0, num_ammounts - 1, ammounts, &mut res, false);
    return res;
}

fn part_2(ingredients: &Vec<Ingredient>) -> i32 {
    let mut res = 0;
    let num_ammounts = ingredients.len();
    let ammounts: Vec<i32> = vec![0; num_ammounts];
    iterate_ammounts_recursive(ingredients, 0, num_ammounts - 1, ammounts, &mut res, true);
    return res;
}

fn main() {
    if let Some(inp) = parse(INPUT) {
        println!("Part 1: {0}", part_1(&inp));
        println!("Part 1: {0}", part_2(&inp));
    }

    println!("Done.");
}
