//use crate::game::Mark;
use crate::protocol::{NetIn, NetOut, Packet};

use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn send_packet(socket: &UdpSocket, addr: SocketAddr, p: &Packet) {
    if let Ok(bytes) = serde_json::to_vec(p) {
        let _ = socket.send_to(&bytes, addr);
    }
}

pub fn run_net(
    socket: UdpSocket,
    server_addr: SocketAddr,
    ui_to_net_rx: mpsc::Receiver<NetOut>,
    net_to_ui_tx: mpsc::Sender<NetIn>,
) {
    let mut buf = [0u8; 4096];

    loop {
        while let Ok(msg) = ui_to_net_rx.try_recv() {
            //match (is_host, msg) {
            match msg {
                NetOut::Join {
                    room_code,
                    client_id,
                    client_nonce,
                } => {
                    let p = Packet::Join {
                        room_code,
                        client_id,
                        client_nonce,
                    };
                    send_packet(&socket, server_addr, &p);
                }
                NetOut::MoveIntent {
                    game_id,
                    client_id,
                    session_token,
                    client_seq,
                    row,
                    col,
                } => {
                    let p = Packet::MoveIntent {
                        game_id,
                        client_id,
                        session_token,
                        client_seq,
                        row,
                        col,
                    };
                    send_packet(&socket, server_addr, &p);
                }
            };
            //thread::sleep(Duration::from_millis(1));
        }
        match socket.recv_from(&mut buf) {
            Ok((amt, src)) => {
                if src != server_addr {
                    continue;
                }

                let packet = match serde_json::from_slice::<Packet>(&buf[..amt]) {
                    Ok(p) => p,
                    Err(_) => continue,
                };

                match packet {
                    Packet::AssignPlayer {
                        game_id,
                        client_id: _,
                        session_token,
                        client_nonce,
                        player,
                    } => {
                        let _ = net_to_ui_tx.send(NetIn::AssignPlayer {
                            game_id,
                            player,
                            client_nonce,
                            session_token,
                        });
                    }
                    Packet::StateSnapshot {
                        game_id,
                        server_seq,
                        board,
                        current_turn,
                        status,
                    } => {
                        let _ = net_to_ui_tx.send(NetIn::StateSnapshot {
                            game_id,
                            server_seq,
                            board,
                            current_turn,
                            status,
                        });
                    }
                    Packet::MoveRejected {
                        reason, server_seq, ..
                    } => {
                        let _ = net_to_ui_tx.send(NetIn::MoveRejected { reason, server_seq });
                    }
                    Packet::JoinRejected { reason } => {
                        let _ = net_to_ui_tx.send(NetIn::JoinRejected { reason });
                    }
                    _ => {}
                }
            }

            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(1)); // backoff
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(1));
            }
        }
    }
}
