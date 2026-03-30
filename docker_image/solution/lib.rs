use crate::help::short_distance;
use crate::help::grid_with_piece;
use crate::help::put_piece;
mod help;
pub fn get_players(lines: &mut impl Iterator<Item = String>) -> (Vec<char>, Vec<char>) {
    let s = lines.next().unwrap();
    if s.contains("p1") {
        (vec!['@', 'a'], vec!['$', 's'])
    } else {
        (vec!['$', 's'], vec!['@', 'a'])
    }
}

pub fn get_grid(lines: &mut impl Iterator<Item = String>) -> Vec<Vec<char>> {
    let mut w = 0;
    let mut h = 0;

    while let Some(line) = lines.next() {
        if line.contains("Anfield") {
            let p: Vec<&str> = line.split_whitespace().collect();

            w = p[1].parse().unwrap();
            h = p[2].trim_end_matches(':').parse().unwrap();
            break;
        }
    }

    if w == 0 {
        return vec![];
    }

    let mut board = Vec::new();

    while board.len() < h {
        let line = lines.next().unwrap();

        if line.trim_start().chars().all(|c| c.is_digit(10)) {
            continue;
        }

        let row: Vec<char> = line[line.len() - w..].chars().collect();
        board.push(row);
    }
    board
}

pub fn get_piece(lines: &mut impl Iterator<Item = String>) -> Vec<Vec<char>> {
    let mut pw = 0;
    let mut ph = 0;

    while let Some(line) = lines.next() {
        if line.contains("Piece") {
            let p: Vec<&str> = line.split_whitespace().collect();

            pw = p[1].parse().unwrap();
            ph = p[2].trim_end_matches(':').parse().unwrap();

            break;
        }
    }

    let mut piece = Vec::new();

    for _ in 0..ph {
        let line = lines.next().unwrap();
        let row: Vec<char> = line[..pw].chars().collect();
        piece.push(row);
    }

    piece
}

pub fn place_piece(
    grid: &Vec<Vec<char>>,
    piece: &Vec<Vec<char>>,
    play: &Vec<char>,
    enemy: &Vec<char>,
) -> (usize, usize) {
    let grid_rows = grid[0].len();
    let piece_rows = piece[0].len();
    let mut distance = ((grid_rows as f32).powf(2.) + (grid.len() as f32).powf(2.)).sqrt();
    let mut sol = (0, 0);

    let (mut xmin, mut xmax, mut ymin, mut ymax) = (grid.len(), 0, grid_rows, 0);
    for yg in 0..grid.len() {
        for xg in 0..grid_rows {
            if play.contains(&grid[yg][xg]) {
                xmin = xmin.min(xg);
                xmax = xmax.max(xg);
                ymin = ymin.min(yg);
                ymax = ymax.max(yg);
            }
        }
    }

    let (mut xi, mut xf, mut yi, mut yf) = (
        0,
        grid_rows - piece_rows + 1,
        0,
        grid.len() - piece.len() + 1,
    );

    let temp = xmin as i32 - piece_rows as i32 - 1;
    if temp > 0 {
        xi = xmin - piece_rows + 1
    }
    if (xmax + piece_rows - 1) < grid_rows {
        xf = xmax + 1
    }
    let temp = ymin as i32 - piece.len() as i32 + 1;
    if temp > 0 {
        yi = ymin - piece.len() + 1
    }
    if (ymax + piece.len() - 1) < grid.len() {
        yf = ymax + 1
    }

    for yg in yi..yf {
        for xg in xi..xf {
            if put_piece(grid, piece, play, xg, yg) {
                let min_dist = short_distance(
                    &grid_with_piece(grid, piece, play, (xg, yg)),
                    distance,
                    play,
                    enemy,
                );
                if min_dist < distance {
                    distance = min_dist;
                    sol = (xg, yg);
                }
            }
        }
    }
    sol
}
