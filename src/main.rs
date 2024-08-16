use std::collections::VecDeque;
use std::fmt;
use std::io;

use rand::{prelude::SliceRandom, SeedableRng};
use rand_chacha::ChaCha8Rng;

enum TileState {
    Untouched,
    Flagged,
    Uncovered,
}

enum FieldState {
    Unsafe,
    Safe,
    Blown,
}

enum Coord {
    Uncover(usize, usize),
    Flag(usize, usize)
}

struct Minefield {
    mines: Vec<Vec<bool>>,
    tiles: Vec<Vec<TileState>>,
    height: usize,
    width: usize,
    tot_mines: usize,
    state: FieldState,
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
            state: FieldState::Unsafe,
        }
    }

    fn uncover(&mut self, row: usize, col: usize) -> () {
        if let Some(tile_row) = self.tiles.get_mut(row) {
            if let Some(tile) = tile_row.get_mut(col) {
                match tile {
                    TileState::Untouched => {
                        *tile = TileState::Uncovered;
                        if self.mines[row][col] {
                            self.state = FieldState::Blown;
                        } else {
                            let mut adj_mines: u8 = 0;
                            let k_range = match row {
                                row if row == self.height-1 => row-1..=row,
                                row if row == 0             =>   row..=row+1,
                                row                       => row-1..=row+1,
                            };
                            for k in k_range {
                                let l_range = match col {
                                    col if col == self.width-1 => col-1..=col,
                                    col if col == 0            =>   col..=col+1,
                                    col                      => col-1..=col+1,
                                };
                                for l in l_range {
                                    if k == row && l == col {
                                        continue;
                                    }
                                    if self.mines[k][l] {
                                        adj_mines += 1;
                                    }
                                }
                            }
                            if adj_mines == 0 {
                                let k_range = match row {
                                    row if row == self.height-1 => row-1..=row,
                                    row if row == 0             =>   row..=row+1,
                                    row                       => row-1..=row+1,
                                };
                                for k in k_range {
                                    let l_range = match col {
                                        col if col == self.width-1 => col-1..=col,
                                        col if col == 0            =>   col..=col+1,
                                        col                      => col-1..=col+1,
                                    };
                                    for l in l_range {
                                        if k == row && l == col {
                                            continue;
                                        }
                                        self.uncover(k, l);
                                    }
                                }
                            }
                        }
                        
                        if let FieldState::Unsafe = self.state {
                            let uncovered_tiles = self.tiles.iter().zip(self.mines.iter())
                                .flat_map(|(x,y)| x.iter().zip(y.iter()))
                                .filter(|(x, &y)| matches!(x, TileState::Uncovered) && !y)
                                .count();
                            if uncovered_tiles == self.height * self.width - self.tot_mines {
                                self.state = FieldState::Safe;
                                for (tile_row, mine_row) in self.tiles.iter_mut().zip(self.mines.iter()) {
                                    for (tile, mine) in tile_row.iter_mut().zip(mine_row.iter()) {
                                        if *mine {
                                            *tile = TileState::Flagged;
                                        }
                                    }
                                }
                            }
                        }
                    }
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

fn get_coords() -> Coord {
    loop {
        let mut cmd = String::new();
        io::stdin().read_line(&mut cmd).expect("Failed to read line");
        let mut cmd_chars: VecDeque<char> = cmd.trim().chars().collect();
        let col: usize;
        let row: usize;
        let mut is_flag = false;
        
        if let Some(coord_prefix) = cmd_chars.front() {
            if *coord_prefix == '!' {
                is_flag = true;
                cmd_chars.pop_front();
            }
        } else {
            println!("no input");
        }

        if let Some(col_index) = cmd_chars.pop_front() {
            if col_index.is_ascii_lowercase() {
                col = (col_index as usize) - ('a' as usize);
            } else if col_index.is_ascii_uppercase() {
                col = ('a'..='z').count() + (col_index as usize) - ('A' as usize);
            } else {
                println!("col index not ascii");
                continue;
            }
        } else {
            println!("no first char");
            continue;
        }

        let row_index: &String = &cmd_chars.iter().collect();
        if let Ok(row_index) = row_index.parse::<usize>() {
            row = row_index;
        } else {
            println!("cannot parse into coordinate");
            continue;
        }
        if is_flag {
            return Coord::Flag(row, col);
        } else {
            return Coord::Uncover(row, col);
        }
    }
}

fn run() -> () {
    let mut minefield = Minefield::new(16, 30, 99, 0);

    loop {
        match minefield.state {
            FieldState::Blown => break,
            FieldState::Safe => break,
            FieldState::Unsafe => {
                println!("{minefield}");

                match get_coords() {
                    Coord::Uncover(row, col) => {
                        minefield.uncover(row, col);
                    },
                    Coord::Flag(row, col) => {
                        minefield.flag(row, col);
                    },
                }
            }
        };
    }
    println!("{minefield}");
}

fn main() {
    run();
}
