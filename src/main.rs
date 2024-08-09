use std::fmt;

use rand::{prelude::SliceRandom, thread_rng};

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
    fn new(height: usize, width: usize, tot_mines: usize) -> Self {
        if tot_mines > height*width {
            panic!("Pidgeonhole principle broken");
        }
        else if tot_mines == height*width {
            panic!("All mines. Abort mission.");
        }

        let mut mines = vec![vec![false;width];height];
        let mut rng = thread_rng();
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
        for x in 'a'..((('a' as u8) + (self.width as u8)) as char) {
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
                        let mut adj_mines: u8 = 0;
                        for k in (i-1)..=(i+1) {
                            for l in (j-1)..=(j+1) {
                                if k == i && l == j {
                                    continue;
                                }
                                if let Some(row) = self.mines.get(k) {
                                    if Some(&true) == row.get(l) {
                                        adj_mines += 1;
                                    }
                                }
                            }
                        }
                        result.push_str(&adj_mines.to_string());
                    }
                }
            }
            result.push('\n');
        }
        result.push_str("   ");
        for x in 'a'..((('a' as u8) + (self.width as u8)) as char) {
            result.push(x);
        } 
        write!(f, "{}", &result)
    }
}

fn main() {
    let mut minefield = Minefield::new(2, 3, 2);
    println!("{minefield:?}");
    println!("{minefield}");
    minefield.uncover(1, 1);
    println!("{minefield:?}");
    println!("{minefield}");
}
