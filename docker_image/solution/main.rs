use solution::get_grid;
use solution::get_piece;
use solution::get_players;
use solution::place_piece;
use std::io::{self, BufRead};
fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines().map(|l| l.unwrap());
    let (play, enemy) = get_players(&mut lines);
    loop {
        let grid = get_grid(&mut lines);
        let piece = get_piece(&mut lines);
        let (piece_x, piece_y) = place_piece(&grid, &piece, &play, &enemy);
        println!("{} {}", piece_x, piece_y);
    }
}