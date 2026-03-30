
pub fn grid_with_piece(
    grid: &[Vec<char>],
    piece: &[Vec<char>],
    play: &[char],
    coords: (usize, usize),
) -> Vec<Vec<char>> {
    let mut new_grid = grid.to_vec();
    let prows = piece[0].len();

    for yg in 0..new_grid.len() {
        for xg in 0..new_grid[0].len() {
            if new_grid[yg][xg] == play[1] {
                new_grid[yg][xg] = play[0]
            }
        }
    }

    for yp in 0..piece.len() {
        for xp in 0..prows {
            if piece[yp][xp] != '.' {
                new_grid[yp + coords.1][xp + coords.0] = play[1]
            }
        }
    }
    new_grid
}

pub fn put_piece(
    grid: &[Vec<char>],
    piece: &[Vec<char>],
    play: &[char],
    xg: usize,
    yg: usize,
) -> bool {
    let mut cross = 0;

    for (yp, row) in piece.iter().enumerate() {
        for (xp, &val) in row.iter().enumerate() {
            if val != '.' {
                let cell = grid.get(yg + yp).and_then(|r| r.get(xg + xp));

                match cell {
                    Some(&c) if play.contains(&c) => cross += 1,
                    Some(&c) if c != '.' => return false,
                    _ => {}
                }

                if cross > 1 {
                    return false;
                }
            }
        }
    }
    cross == 1
}

pub fn short_distance(
    grid: &Vec<Vec<char>>,
    distance: f32,
    play: &Vec<char>,
    enemy: &Vec<char>,
) -> f32 {
    let mut min_dist = distance;
    for (yg, row) in grid.iter().enumerate() {
        for (xg, &cell) in row.iter().enumerate() {
            if cell == play[1] {
                for (ye, enemy_row) in grid.iter().enumerate() {
                    for (xe, &enemy_cell) in enemy_row.iter().enumerate() {
                        if enemy.contains(&enemy_cell) {
                            let dist = (((ye as f32) - (yg as f32)).powf(2.)
                                + ((xe as f32) - (xg as f32)).powf(2.))
                            .sqrt();
                            min_dist = min_dist.min(dist);
                        }
                    }
                }
            }
        }
    }
    min_dist
}
