use raylib::prelude::*;
use std::thread;
use std::{net::SocketAddr, net::UdpSocket, sync::mpsc};

use std::time::{SystemTime, UNIX_EPOCH};

use rust_udp::game::Board;
use rust_udp::net::run_net;
use rust_udp::protocol::{NetIn, NetOut};
use rust_udp::session::GameSession;
use rust_udp::ui::{Grid, get_click, render};

fn gen_id() -> u64 {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    t ^ ((std::process::id() as u64) << 32)
}

fn arg_value(flag: &str) -> Option<String> {
    let mut args = std::env::args();
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn main() {
    let server = arg_value("--server").unwrap_or_else(|| "127.0.0.1:4000".to_string());
    let room_code = arg_value("--room").unwrap_or_else(|| "default-room".to_string());
    let server_addr: SocketAddr = server.parse().expect("bad --server address");

    let socket = UdpSocket::bind("0.0.0.0:0").expect("bind failed");
    socket
        .set_nonblocking(true)
        .expect("set_nonblocking failed");

    let (ui_to_net_tx, ui_to_net_rx) = mpsc::channel::<NetOut>();
    let (net_to_ui_tx, net_to_ui_rx) = mpsc::channel::<NetIn>();

    let client_id = gen_id();
    let join_nonce = gen_id();

    let sock_clone = socket.try_clone().expect("socket clone failed");
    thread::spawn(move || {
        run_net(sock_clone, server_addr, ui_to_net_rx, net_to_ui_tx);
    });

    let (mut rl, thread) = raylib::init()
        .size(400, 400)
        .title("Host")
        .log_level(TraceLogLevel::LOG_NONE)
        .build();

    let grid = Grid::new(0, 0, 50);
    let mut board = Board::new();

    let mut session: GameSession = GameSession::new(client_id, join_nonce, room_code);
    let _ = ui_to_net_tx.send(session.initial_join());

    while !rl.window_should_close() {
        while let Ok(evt) = net_to_ui_rx.try_recv() {
            match evt {
                NetIn::AssignPlayer {
                    game_id: gid,
                    player,
                    client_nonce,
                    session_token,
                } => session.on_assign_player(gid, client_nonce, player, session_token),

                NetIn::StateSnapshot {
                    game_id: gid,
                    server_seq,
                    board: cells,
                    current_turn,
                    status,
                } => session.on_snapshot(gid, server_seq, &mut board, cells, current_turn, status),

                NetIn::MoveRejected { reason, server_seq } => {
                    eprintln!("Move rejected: {reason} (server_seq={server_seq})");
                }
                NetIn::JoinRejected { reason } => {
                    session.on_join_rejected(reason);
                }
            }
        }

        if let Some(msg) = session.maybe_retry_join() {
            let _ = ui_to_net_tx.send(msg);
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);
        render(&board, &grid, &mut d);

        if let Some((row, col)) = get_click(&d, &grid) {
            if let Some(msg) = session.make_move_intent(&board, row, col) {
                let _ = ui_to_net_tx.send(msg);
            }
        }
    }
}
