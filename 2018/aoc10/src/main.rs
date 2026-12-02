use std::ops::{Add, Sub};

const INPUT: &str = include_str!("../input.txt");

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Coord2d {
    x: isize,
    y: isize,
}

impl Add for Coord2d {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coord2d {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct PointOfLight {
    pos: Coord2d,
    vel: Coord2d,
}

impl PointOfLight {
    fn new(px: isize, py: isize, vx: isize, vy: isize) -> Self {
        Self {
            pos: Coord2d { x: px, y: py },
            vel: Coord2d { x: vx, y: vy },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "
position=< 9,  1> velocity=< 0,  2>
position=< 7,  0> velocity=<-1,  0>
position=< 3, -2> velocity=<-1,  1>
position=< 6, 10> velocity=<-2, -1>
position=< 2, -4> velocity=< 2,  2>
position=<-6, 10> velocity=< 2, -2>
position=< 1,  8> velocity=< 1, -1>
position=< 1,  7> velocity=< 1,  0>
position=<-3, 11> velocity=< 1, -2>
position=< 7,  6> velocity=<-1, -1>
position=<-2,  3> velocity=< 1,  0>
position=<-4,  3> velocity=< 2,  0>
position=<10, -3> velocity=<-1,  1>
position=< 5, 11> velocity=< 1, -2>
position=< 4,  7> velocity=< 0, -1>
position=< 8, -2> velocity=< 0,  1>
position=<15,  0> velocity=<-2,  0>
position=< 1,  6> velocity=< 1,  0>
position=< 8,  9> velocity=< 0, -1>
position=< 3,  3> velocity=<-1,  1>
position=< 0,  5> velocity=< 0, -1>
position=<-2,  2> velocity=< 2,  0>
position=< 5, -2> velocity=< 1,  2>
position=< 1,  4> velocity=< 2,  1>
position=<-2,  7> velocity=< 2, -2>
position=< 3,  6> velocity=<-1, -1>
position=< 5,  0> velocity=< 1,  0>
position=<-6,  0> velocity=< 2,  0>
position=< 5,  9> velocity=< 1, -2>
position=<14,  7> velocity=<-2,  0>
position=<-3,  6> velocity=< 2, -1>
";

    #[test]
    fn test_a() {
        assert_eq!(
            parse(TEST_INPUT),
            Some(vec![
                PointOfLight::new(9, 1, 0, 2),
                PointOfLight::new(7, 0, -1, 0),
                PointOfLight::new(3, -2, -1, 1),
                PointOfLight::new(6, 10, -2, -1),
                PointOfLight::new(2, -4, 2, 2),
                PointOfLight::new(-6, 10, 2, -2),
                PointOfLight::new(1, 8, 1, -1),
                PointOfLight::new(1, 7, 1, 0),
                PointOfLight::new(-3, 11, 1, -2),
                PointOfLight::new(7, 6, -1, -1),
                PointOfLight::new(-2, 3, 1, 0),
                PointOfLight::new(-4, 3, 2, 0),
                PointOfLight::new(10, -3, -1, 1),
                PointOfLight::new(5, 11, 1, -2),
                PointOfLight::new(4, 7, 0, -1),
                PointOfLight::new(8, -2, 0, 1),
                PointOfLight::new(15, 0, -2, 0),
                PointOfLight::new(1, 6, 1, 0),
                PointOfLight::new(8, 9, 0, -1),
                PointOfLight::new(3, 3, -1, 1),
                PointOfLight::new(0, 5, 0, -1),
                PointOfLight::new(-2, 2, 2, 0),
                PointOfLight::new(5, -2, 1, 2),
                PointOfLight::new(1, 4, 2, 1),
                PointOfLight::new(-2, 7, 2, -2),
                PointOfLight::new(3, 6, -1, -1),
                PointOfLight::new(5, 0, 1, 0),
                PointOfLight::new(-6, 0, 2, 0),
                PointOfLight::new(5, 9, 1, -2),
                PointOfLight::new(14, 7, -2, 0),
                PointOfLight::new(-3, 6, 2, -1),
            ])
        );
    }

    #[test]
    fn test_aa() {
        let lights = parse(TEST_INPUT);
        assert!(lights.is_some());
        let lights = lights.unwrap();
        assert_eq!(
            ascii_art(&lights).trim(),
            "
........#.............
................#.....
.........#.#..#.......
......................
#..........#.#.......#
...............#......
....#.................
..#.#....#............
.......#..............
......#...............
...#...#.#...#........
....#..#..#.........#.
.......#..............
...........#..#.......
#...........#.........
...#.......#..........
"
            .trim()
        );
    }

    #[test]
    fn test_ab() {
        let lights = parse(TEST_INPUT);
        assert!(lights.is_some());
        let mut lights = lights.unwrap();
        step(&mut lights);
        assert_eq!(
            ascii_art(&lights).trim(),
            "
......................
......................
..........#....#......
........#.....#.......
..#.........#......#..
......................
......#...............
....##.........#......
......#.#.............
.....##.##..#.........
........#.#...........
........#...#.....#...
..#...........#.......
....#.....#.#.........
......................
......................
"
            .trim()
        );
    }

    #[test]
    fn test_ac() {
        let lights = parse(TEST_INPUT);
        assert!(lights.is_some());
        let mut lights = lights.unwrap();
        step(&mut lights);
        step(&mut lights);
        assert_eq!(
            ascii_art(&lights).trim(),
            "
......................
......................
......................
..............#.......
....#..#...####..#....
......................
........#....#........
......#.#.............
.......#...#..........
.......#..#..#.#......
....#....#.#..........
.....#...#...##.#.....
........#.............
......................
......................
......................
"
            .trim()
        );
    }

    #[test]
    fn test_ad() {
        let lights = parse(TEST_INPUT);
        assert!(lights.is_some());
        let mut lights = lights.unwrap();
        step(&mut lights);
        step(&mut lights);
        step(&mut lights);
        assert_eq!(
            ascii_art(&lights).trim(),
            "
......................
......................
......................
......................
......#...#..###......
......#...#...#.......
......#...#...#.......
......#####...#.......
......#...#...#.......
......#...#...#.......
......#...#...#.......
......#...#..###......
......................
......................
......................
......................
"
            .trim()
        );
    }

    #[test]
    fn test_ae() {
        let lights = parse(TEST_INPUT);
        assert!(lights.is_some());
        let mut lights = lights.unwrap();
        step(&mut lights);
        step(&mut lights);
        step(&mut lights);
        step(&mut lights);
        assert_eq!(
            ascii_art(&lights).trim(),
            "
......................
......................
......................
............#.........
........##...#.#......
......#.....#..#......
.....#..##.##.#.......
.......##.#....#......
...........#....#.....
..............#.......
....#......#...#......
.....#.....##.........
...............#......
...............#......
......................
......................
"
            .trim()
        );
    }
}

fn parse(input: &str) -> Option<Vec<PointOfLight>> {
    let mut res = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut spl1 = line.split('<');
        spl1.next()?;
        let mut spl2 = spl1.next()?.split('>');
        let mut spl3 = spl2.next()?.split(',');

        let px: isize = spl3.next()?.trim().parse().ok()?;
        let py: isize = spl3.next()?.trim().parse().ok()?;

        let mut spl2 = spl1.next()?.split('>');
        let mut spl3 = spl2.next()?.split(',');

        let vx: isize = spl3.next()?.trim().parse().ok()?;
        let vy: isize = spl3.next()?.trim().parse().ok()?;

        res.push(PointOfLight::new(px, py, vx, vy));
    }

    return Some(res);
}

fn step(lights: &mut Vec<PointOfLight>) {
    for light in lights.iter_mut() {
        light.pos = light.pos + light.vel;
    }
}

fn unstep(lights: &mut Vec<PointOfLight>) {
    for light in lights.iter_mut() {
        light.pos = light.pos - light.vel;
    }
}

#[derive(Debug)]
struct AsciiArtSize {
    real_min_x: isize,
    real_max_x: isize,
    real_min_y: isize,
    real_max_y: isize,
    draw_min_x: isize,
    draw_max_x: isize,
    draw_min_y: isize,
    draw_max_y: isize,
}

fn ascii_art_size(lights: &Vec<PointOfLight>) -> AsciiArtSize {
    let mut res = AsciiArtSize {
        real_min_x: isize::MAX,
        real_max_x: isize::MIN,
        real_min_y: isize::MAX,
        real_max_y: isize::MIN,
        // hardcoded values from TEST_INPUT
        draw_min_x: -6,
        draw_max_x: 15,
        draw_min_y: -4,
        draw_max_y: 11,
    };

    for light in lights {
        res.real_min_x = res.real_min_x.min(light.pos.x);
        res.real_max_x = res.real_max_x.max(light.pos.x);
        res.real_min_y = res.real_min_y.min(light.pos.y);
        res.real_max_y = res.real_max_y.max(light.pos.y);
        res.draw_min_x = res.draw_min_x.min(light.pos.x);
        res.draw_max_x = res.draw_max_x.max(light.pos.x);
        res.draw_min_y = res.draw_min_y.min(light.pos.y);
        res.draw_max_y = res.draw_max_y.max(light.pos.y);
    }

    return res;
}

fn ascii_art(lights: &Vec<PointOfLight>) -> String {
    let size = ascii_art_size(lights);

    let height = (size.draw_max_y - size.draw_min_y + 1) as usize;
    let width = (size.draw_max_x - size.draw_min_x + 1) as usize;
    let mut img: Vec<Vec<char>> = Vec::with_capacity(height);
    for _ in 0..height {
        img.push(vec!['.'; width]);
    }

    for light in lights {
        img[(light.pos.y - size.draw_min_y) as usize][(light.pos.x - size.draw_min_x) as usize] =
            '#';
    }

    // slow
    //let s: String = img
    //    .iter()
    //    .map(|line| -> String {
    //        return format!("{0}\n", line.iter().collect::<String>());
    //    })
    //    .collect();

    let mut s: String = String::with_capacity(height * (width + 1) + 5);
    for line in img {
        for c in line {
            s.push(c);
        }
        s.push('\n');
    }

    return s;
}

fn ascii_art_area(size: AsciiArtSize) -> (usize, usize) {
    let height = (size.real_max_y - size.real_min_y + 1) as usize;
    let width = (size.real_max_x - size.real_min_x + 1) as usize;
    return (height, width);
}

fn part_1(lights: &mut Vec<PointOfLight>) {
    let mut prev_size = ascii_art_area(ascii_art_size(lights));
    let mut steps = 0;
    loop {
        steps += 1;
        step(lights);
        let size = ascii_art_area(ascii_art_size(lights));

        if size > prev_size {
            break;
        }
        prev_size = size;
    }
    unstep(lights);

    println!(
        "Part 1: steps {0}\n{1}\nPart 2: {2}",
        steps,
        ascii_art(lights),
        steps - 1
    );
}

fn main() {
    if let Some(mut lights) = parse(INPUT) {
        part_1(&mut lights);
    }
    println!("Done.");
}
