use rand::{thread_rng, prelude::SliceRandom};

struct Minefield {
    mines: Vec<Vec<bool>>,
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
        let mut mines = vec![vec![false;height];width];
        let mut rng = thread_rng();
        let mut rand_mines: Vec<bool> = vec![true;tot_mines];
        rand_mines.extend(vec![false;height*width-tot_mines]);
        println!("{rand_mines:?}");
        rand_mines.shuffle(&mut rng);
        println!("{rand_mines:?}");

        for col in mines.iter_mut() {
            for mut mine in col.iter_mut() {
                *mine = rand_mines.pop().unwrap();
            }
        }
        
        Minefield {
            mines,
            height,
            width,
            tot_mines,
        }
    }
}


fn main() {
    let mut minefield = Minefield::new(2, 3, 6);
    println!("{:?}", minefield.mines);
}
