use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum GameStatus {
    Playing,
    Win(Mark),
    Draw,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mark {
    X,
    O,
}

pub struct Board {
    pub cells: [[Option<Mark>; 3]; 3],
    pub current_turn: Mark,
    pub status: GameStatus,
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[None; 3]; 3],
            current_turn: Mark::X,
            status: GameStatus::Playing,
        }
    }
}

pub fn validate_move(board: &Board, row: usize, col: usize, player: Mark) -> bool {
    board.status == GameStatus::Playing
        && board.current_turn == player
        && row < 3
        && col < 3
        && board.cells[row][col].is_none()
}

pub fn apply_move(board: &mut Board, row: usize, col: usize, player: Mark) {
    // After the validation assign the player's mark instantly to the corresponding cell.
    board.cells[row][col] = Some(player);

    // Check game status.
    if check_win(&board.cells, player) {
        board.status = GameStatus::Win(player);
    } else if board.cells.iter().flatten().all(|c| c.is_some()) {
        board.status = GameStatus::Draw;
    } else {
        // If none of the above, switch turns.
        board.current_turn = match player {
            Mark::X => Mark::O,
            Mark::O => Mark::X,
        };
    }
}

fn check_win(cells: &[[Option<Mark>; 3]; 3], mark: Mark) -> bool {
    let m = Some(mark);
    let wins = [
        [(0, 0), (0, 1), (0, 2)],
        [(1, 0), (1, 1), (1, 2)],
        [(2, 0), (2, 1), (2, 2)],
        [(0, 0), (1, 0), (2, 0)],
        [(0, 1), (1, 1), (2, 1)],
        [(0, 2), (1, 2), (2, 2)],
        [(0, 0), (1, 1), (2, 2)],
        [(0, 2), (1, 1), (2, 0)],
    ];
    wins.iter()
        .any(|line| line.iter().all(|&(r, c)| cells[r][c] == m))
}
