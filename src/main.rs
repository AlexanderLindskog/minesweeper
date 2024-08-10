use std::fmt;

use rand::{prelude::SliceRandom, thread_rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

enum TileState {
    Untouched,
    Flagged,
    Uncovered,
}

struct Minefield {
    mines: Vec<Vec<bool>>,
    tiles: Vec<Vec<TileState>>,
    height: usize,
    width: usize,
    tot_mines: usize,
}

impl Minefield {
    fn new(height: usize, width: usize, tot_mines: usize, rng_seed: u64) -> Self {
        if tot_mines > height*width {
            panic!("Pidgeonhole principle broken");
        }
        else if tot_mines == height*width {
            panic!("All mines. Abort mission.");
        }

        let mut mines = vec![vec![false;width];height];
        let mut rng = ChaCha8Rng::seed_from_u64(rng_seed);
        let mut rand_mines: Vec<bool> = vec![true;tot_mines];
        rand_mines.extend(vec![false;height*width-tot_mines]);
        rand_mines.shuffle(&mut rng);

        for row in mines.iter_mut() {
            for  mine in row.iter_mut() {
                *mine = rand_mines.pop().unwrap();
            }
        }

        let mut tiles: Vec<Vec<TileState>> = Vec::with_capacity(height);
        for _ in 0..height {
            let mut row: Vec<TileState> = Vec::with_capacity(width);
            for _ in 0..width {
                row.push(TileState::Untouched);
            }
            tiles.push(row);
        }
        
        Minefield {
            mines,
            tiles,
            height,
            width,
            tot_mines,
        }
    }

    fn uncover(&mut self, row: usize, col: usize) -> () {
        if let Some(row) = self.tiles.get_mut(row) {
            if let Some(tile) = row.get_mut(col) {
                match tile {
                    TileState::Untouched => *tile = TileState::Uncovered,
                    TileState::Flagged => (),
                    TileState::Uncovered => (),
                }
            }
        }
    }

    fn flag(&mut self, row: usize, col: usize) -> () {
        if let Some(row) = self.tiles.get_mut(row) {
            if let Some(tile) = row.get_mut(col) {
                match tile {
                    TileState::Untouched => *tile = TileState::Flagged,
                    TileState::Flagged => *tile = TileState::Untouched,
                    TileState::Uncovered => (),
                }
            }
        }
    }
}

impl fmt::Debug for Minefield {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut result = String::new();

        for (i, row) in self.tiles.iter().enumerate() {
            result.push_str(&format!("{:>2}:", i));
            for (j, tile) in row.iter().enumerate() {
                let mut x: char;
                match tile {
                    TileState::Flagged => x = 'f',
                    TileState::Uncovered => x = 'u',
                    TileState::Untouched => x = 'o',
                }
                if self.mines[i][j] {
                    x = x.to_ascii_uppercase();
                } 
                result.push(x);
            }
            result.push('\n');
        }
        result.push_str("   ");
        for (i, x) in ('a'..='z').chain('A'..='Z').enumerate() {
            if i >= self.width {
                break;
            }
            result.push(x);
        }
        write!(f, "{}", &result)
    }
}

impl fmt::Display for Minefield {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut result = String::new();

        for (i, row) in self.tiles.iter().enumerate() {
            result.push_str(&format!("{:>2}:", i));
            for (j, tile) in row.iter().enumerate() {
                match *tile {
                    TileState::Untouched => result.push(' '),
                    TileState::Flagged => result.push('F'),
                    TileState::Uncovered => {
                        if self.mines[i][j] {
                            result.push('X');
                        } else {
                            let mut adj_mines: u8 = 0;
                            let k_range = match i {
                                i if i == self.height-1 => i-1..=i,
                                i if i == 0             =>   i..=i+1,
                                i                       => i-1..=i+1,
                            };
                            for k in k_range {
                                let l_range = match j {
                                    j if j == self.width-1 => j-1..=j,
                                    j if j == 0            =>   j..=j+1,
                                    j                      => j-1..=j+1,
                                };
                                for l in l_range {
                                    if k == i && l == j {
                                        continue;
                                    }
                                    if self.mines[k][l] {
                                        adj_mines += 1;
                                    }
                                }
                            }
                            result.push_str(&adj_mines.to_string());
                        }
                    }
                }
            }
            result.push('\n');
        }
        result.push_str("   ");
        for (i, x) in ('a'..='z').chain('A'..='Z').enumerate() {
            if i >= self.width {
                break;
            }
            result.push(x);
        }
        write!(f, "{}", &result)
    }
}

fn main() {
    let mut minefield = Minefield::new(16, 30, 99, 0);
    println!("{minefield:?}");
    println!("{minefield}");
    for i in 0..minefield.height {
        for j in 0..minefield.width {
            minefield.uncover(i, j);
        }
    }
    println!("{minefield:?}");
    println!("{minefield}");
}
