use crate::game::{Board, GameStatus, Mark};
use crate::protocol::NetOut;
use std::time::{Duration, Instant};

pub struct GameSession {
    client_id: u64,
    join_nonce: u64,
    room_code: String,

    game_id: Option<u64>,
    my_mark: Option<Mark>,

    session_token: Option<u64>,
    join_rejected: bool,

    last_server_seq: u32,
    client_seq: u32,
    next_join_retry: Instant,
}

impl GameSession {
    pub fn new(client_id: u64, join_nonce: u64, room_code: String) -> Self {
        Self {
            client_id,
            join_nonce,
            room_code,
            game_id: None,
            my_mark: None,
            session_token: None,
            join_rejected: false,
            last_server_seq: 0,
            client_seq: 0,
            next_join_retry: Instant::now(),
        }
    }

    pub fn initial_join(&mut self) -> NetOut {
        self.next_join_retry = Instant::now() + Duration::from_millis(300);
        NetOut::Join {
            room_code: self.room_code.clone(),
            client_id: self.client_id,
            client_nonce: self.join_nonce,
        }
    }

    pub fn on_join_rejected(&mut self, reason: String) {
        self.join_rejected = true;
        eprintln!("Join rejected: {reason}");
    }

    pub fn maybe_retry_join(&mut self) -> Option<NetOut> {
        if self.join_rejected {
            return None;
        }
        if self.my_mark.is_none() && Instant::now() >= self.next_join_retry {
            self.next_join_retry = Instant::now() + Duration::from_millis(300);
            return Some(NetOut::Join {
                room_code: self.room_code.clone(),
                client_id: self.client_id,
                client_nonce: self.join_nonce,
            });
        }
        None
    }

    pub fn on_assign_player(
        &mut self,
        gid: u64,
        client_nonce: u64,
        player: Mark,
        session_token: u64,
    ) {
        if client_nonce != self.join_nonce {
            return;
        }
        match self.game_id {
            None => self.game_id = Some(gid),
            Some(current) if current != gid => return,
            _ => {}
        }
        self.my_mark = Some(player);
        self.session_token = Some(session_token);
    }

    pub fn on_snapshot(
        &mut self,
        gid: u64,
        server_seq: u32,
        board: &mut Board,
        cells: [[Option<Mark>; 3]; 3],
        current_turn: Mark,
        status: GameStatus,
    ) {
        if self.game_id.is_none() {
            self.game_id = Some(gid);
        }

        if Some(gid) != self.game_id {
            return;
        }

        if server_seq < self.last_server_seq {
            return;
        }

        board.cells = cells;
        board.current_turn = current_turn;
        board.status = status;
        self.last_server_seq = server_seq;
    }

    pub fn make_move_intent(&mut self, board: &Board, row: usize, col: usize) -> Option<NetOut> {
        let (gid, mark, token) = (self.game_id?, self.my_mark?, self.session_token?);

        if row >= 3 || col >= 3 {
            return None;
        }

        if board.status != GameStatus::Playing || board.current_turn != mark {
            return None;
        }
        self.client_seq = self.client_seq.saturating_add(1);
        Some(NetOut::MoveIntent {
            game_id: gid,
            client_id: self.client_id,
            session_token: token,
            client_seq: self.client_seq,
            row: row as u8,
            col: col as u8,
        })
    }
}
