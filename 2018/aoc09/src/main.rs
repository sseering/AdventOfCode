use std::{
    collections::LinkedList,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
struct MarbleGameSlow {
    circle: Vec<usize>,
    current_marble_idx: usize,
    player_scores: Vec<usize>,
    current_player_idx: usize,
}

impl MarbleGameSlow {
    fn new(num_players: usize) -> Self {
        Self {
            circle: vec![0],
            current_marble_idx: 0,
            player_scores: vec![0; num_players],
            current_player_idx: 0,
        }
    }

    fn play_until(&mut self, last_marble_worth: usize) {
        let mut start = Instant::now();
        for marble_worth in 1..=last_marble_worth {
            let end = Instant::now();
            if (end - start) > Duration::from_secs(3) {
                start = end;
                eprintln!("{0}/{1}", marble_worth, last_marble_worth);
            }

            if marble_worth % 23 == 0 {
                self.player_scores[self.current_player_idx] += marble_worth;
                self.current_marble_idx =
                    (self.current_marble_idx + self.circle.len() - 7) % self.circle.len();
                self.player_scores[self.current_player_idx] +=
                    self.circle.remove(self.current_marble_idx);
                self.current_marble_idx = self.current_marble_idx % self.circle.len();
            } else {
                // if self.circle.len() == 1 {
                //     self.circle.insert(1, marble_worth);
                //     self.current_marble_idx = 1;
                // } else {
                self.current_marble_idx = (self.current_marble_idx + 1) % self.circle.len();
                self.circle
                    .insert(self.current_marble_idx + 1, marble_worth);
                self.current_marble_idx = (self.current_marble_idx + 1) % self.circle.len();
                // }
            }
            self.current_player_idx = (self.current_player_idx + 1) % self.player_scores.len();
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct MarbleGame {
    circle: LinkedList<usize>,
    current_marble_idx: usize,
    player_scores: Vec<usize>,
    current_player_idx: usize,
}

impl MarbleGame {
    fn new(num_players: usize) -> Self {
        Self {
            circle: LinkedList::from([0]),
            current_marble_idx: 0,
            player_scores: vec![0; num_players],
            current_player_idx: 0,
        }
    }

    fn play_until(&mut self, last_marble_worth: usize) {
        // TODO std::collections::linked_list::CursorMut is needed here and only available in nightly
        // let mut cur = self.circle.cursor_front_mut();
        for marble_worth in 1..=last_marble_worth {
            if marble_worth % 23 == 0 {
                // self.player_scores[self.current_player_idx] += marble_worth;
                // self.current_marble_idx =
                //     (self.current_marble_idx + self.circle.len() - 7) % self.circle.len();
                // self.player_scores[self.current_player_idx] +=
                //     self.circle.remove(self.current_marble_idx);
                // self.current_marble_idx = self.current_marble_idx % self.circle.len();
            } else {
                //self.current_marble_idx = (self.current_marble_idx + 1) % self.circle.len();
                //self.circle
                //    .insert(self.current_marble_idx + 1, marble_worth);
                //self.current_marble_idx = (self.current_marble_idx + 1) % self.circle.len();
            }
            self.current_player_idx = (self.current_player_idx + 1) % self.player_scores.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a() {
        let mg = MarbleGameSlow::new(9);
        assert_eq!(
            mg,
            MarbleGameSlow {
                circle: vec![0],
                current_marble_idx: 0,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                current_player_idx: 0,
            }
        );
    }

    #[test]
    fn test_aa() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(1);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 1,
                current_player_idx: 1,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 1],
            }
        );
    }

    #[test]
    fn test_ab() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(2);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 1,
                current_player_idx: 2,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 2, 1],
            }
        );
    }

    #[test]
    fn test_ac() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(3);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 3,
                current_player_idx: 3,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 2, 1, 3],
            }
        );
    }

    #[test]
    fn test_ad() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(4);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 1,
                current_player_idx: 4,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 4, 2, 1, 3],
            }
        );
    }

    #[test]
    fn test_ae() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(5);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 3,
                current_player_idx: 5,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 4, 2, 5, 1, 3],
            }
        );
    }

    #[test]
    fn test_af() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(6);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 5,
                current_player_idx: 6,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 4, 2, 5, 1, 6, 3],
            }
        );
    }

    #[test]
    fn test_ag() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(7);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 7,
                current_player_idx: 7,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 4, 2, 5, 1, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_ah() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(8);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 1,
                current_player_idx: 8,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 2, 5, 1, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_ai() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(9);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 3,
                current_player_idx: 0,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 5, 1, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_aj() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(10);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 5,
                current_player_idx: 1,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 1, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_ak() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(11);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 7,
                current_player_idx: 2,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 11, 1, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_al() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(12);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 9,
                current_player_idx: 3,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 11, 1, 12, 6, 3, 7],
            }
        );
    }

    #[test]
    fn test_am() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(13);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 11,
                current_player_idx: 4,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 7],
            }
        );
    }

    #[test]
    fn test_an() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(14);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 13,
                current_player_idx: 5,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7],
            }
        );
    }

    #[test]
    fn test_ao() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(15);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 15,
                current_player_idx: 6,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 8, 4, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15],
            }
        );
    }

    #[test]
    fn test_ap() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(16);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 1,
                current_player_idx: 7,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 16, 8, 4, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15],
            }
        );
    }

    #[test]
    fn test_aq() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(17);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 3,
                current_player_idx: 8,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![0, 16, 8, 17, 4, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15],
            }
        );
    }

    #[test]
    fn test_ar() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(18);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 5,
                current_player_idx: 0,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 9, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15
                ],
            }
        );
    }

    #[test]
    fn test_as() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(19);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 7,
                current_player_idx: 1,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 9, 19, 2, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15
                ],
            }
        );
    }

    #[test]
    fn test_at() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(20);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 9,
                current_player_idx: 2,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 9, 19, 2, 20, 10, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15
                ],
            }
        );
    }

    #[test]
    fn test_au() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(21);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 11,
                current_player_idx: 3,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 9, 19, 2, 20, 10, 21, 5, 11, 1, 12, 6, 13, 3, 14, 7, 15
                ],
            }
        );
    }

    #[test]
    fn test_av() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(22);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 13,
                current_player_idx: 4,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 9, 19, 2, 20, 10, 21, 5, 22, 11, 1, 12, 6, 13, 3, 14, 7,
                    15
                ],
            }
        );
    }

    #[test]
    fn test_aw() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(23);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 6,
                current_player_idx: 5,
                player_scores: vec![0, 0, 0, 0, 32, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 19, 2, 20, 10, 21, 5, 22, 11, 1, 12, 6, 13, 3, 14, 7, 15
                ],
            }
        );
    }

    #[test]

    fn test_ax() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(24);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 8,
                current_player_idx: 6,
                player_scores: vec![0, 0, 0, 0, 32, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 19, 2, 24, 20, 10, 21, 5, 22, 11, 1, 12, 6, 13, 3, 14, 7,
                    15
                ],
            }
        );
    }

    #[test]
    fn test_ay() {
        let mut mg = MarbleGameSlow::new(9);
        mg.play_until(25);
        assert_eq!(
            mg,
            MarbleGameSlow {
                current_marble_idx: 10,
                current_player_idx: 7,
                player_scores: vec![0, 0, 0, 0, 32, 0, 0, 0, 0],
                circle: vec![
                    0, 16, 8, 17, 4, 18, 19, 2, 24, 20, 25, 10, 21, 5, 22, 11, 1, 12, 6, 13, 3, 14,
                    7, 15
                ],
            }
        );
    }

    #[test]
    fn test_b() {
        let mut mg = MarbleGameSlow::new(10);
        mg.play_until(1618);
        assert_eq!(mg.player_scores.into_iter().max().unwrap(), 8317);
    }

    #[test]
    fn test_c() {
        let mut mg = MarbleGameSlow::new(13);
        mg.play_until(7999);
        assert_eq!(mg.player_scores.into_iter().max().unwrap(), 146373);
    }

    #[test]
    fn test_d() {
        let mut mg = MarbleGameSlow::new(17);
        mg.play_until(1104);
        assert_eq!(mg.player_scores.into_iter().max().unwrap(), 2764);
    }

    #[test]
    fn test_e() {
        let mut mg = MarbleGameSlow::new(21);
        mg.play_until(6111);
        assert_eq!(mg.player_scores.into_iter().max().unwrap(), 54718);
    }

    #[test]
    fn test_f() {
        let mut mg = MarbleGameSlow::new(30);
        mg.play_until(5807);
        assert_eq!(mg.player_scores.into_iter().max().unwrap(), 37305);
    }

    #[test]
    fn test_g() {
        let mg = MarbleGame::new(9);
        assert_eq!(
            mg,
            MarbleGame {
                circle: LinkedList::from([0]),
                current_marble_idx: 0,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                current_player_idx: 0,
            }
        );
    }

    #[test]
    fn test_aaa() {
        let mut mg = MarbleGame::new(9);
        mg.play_until(1);
        assert_eq!(
            mg,
            MarbleGame {
                current_marble_idx: 1,
                current_player_idx: 1,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: LinkedList::from([0, 1]),
            }
        );
    }

    #[test]
    fn test_aab() {
        let mut mg = MarbleGame::new(9);
        mg.play_until(2);
        assert_eq!(
            mg,
            MarbleGame {
                current_marble_idx: 1,
                current_player_idx: 2,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: LinkedList::from([0, 2, 1]),
            }
        );
    }

    #[test]
    fn test_aac() {
        let mut mg = MarbleGame::new(9);
        mg.play_until(3);
        assert_eq!(
            mg,
            MarbleGame {
                current_marble_idx: 3,
                current_player_idx: 3,
                player_scores: vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
                circle: LinkedList::from([0, 2, 1, 3]),
            }
        );
    }
}

fn main() {
    const INPUT_NUM_PLAYERS: usize = 10;
    const INPUT_LAST_MARBLE_WORTH: usize = 100;

    let mut mg = MarbleGameSlow::new(INPUT_NUM_PLAYERS);
    mg.play_until(INPUT_LAST_MARBLE_WORTH);
    println!("Part 1: {0}", mg.player_scores.into_iter().max().unwrap());

    // let mut mg = MarbleGame::new(INPUT_NUM_PLAYERS);
    // mg.play_until(INPUT_LAST_MARBLE_WORTH * 100);
    // println!("Part 2: {0}", mg.player_scores.into_iter().max().unwrap());

    println!("Done.");
}
