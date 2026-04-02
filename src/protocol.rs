use crate::game::{GameStatus, Mark};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub enum NetOut {
    Join {
        room_code: String,
        client_id: u64,
        client_nonce: u64,
    },
    MoveIntent {
        game_id: u64,
        client_id: u64,
        session_token: u64,
        client_seq: u32,
        row: u8,
        col: u8,
    },
}

#[derive(Debug, Clone)]
pub enum NetIn {
    AssignPlayer {
        game_id: u64,
        player: Mark,
        client_nonce: u64,
        session_token: u64,
    },
    StateSnapshot {
        game_id: u64,
        server_seq: u32,
        board: [[Option<Mark>; 3]; 3],
        current_turn: Mark,
        status: GameStatus,
    },
    MoveRejected {
        reason: String,
        server_seq: u32,
    },
    JoinRejected {
        reason: String,
    },
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum Packet {
    Join {
        room_code: String,
        client_id: u64,
        client_nonce: u64,
    },
    MoveIntent {
        game_id: u64,
        client_id: u64,
        session_token: u64,
        client_seq: u32,
        row: u8,
        col: u8,
    },
    AssignPlayer {
        game_id: u64,
        client_id: u64,
        client_nonce: u64,
        player: Mark,
        session_token: u64,
    },
    StateSnapshot {
        game_id: u64,
        server_seq: u32,
        board: [[Option<Mark>; 3]; 3],
        current_turn: Mark,
        status: GameStatus,
    },
    MoveRejected {
        game_id: u64,
        client_id: u64,
        client_seq: u32,
        reason: String,
        server_seq: u32,
    },
    JoinRejected {
        reason: String,
    },
}
