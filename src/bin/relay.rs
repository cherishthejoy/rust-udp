use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::net::UdpSocket;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rust_udp::game::apply_move;
use rust_udp::game::validate_move;
use rust_udp::game::{Board, Mark};
use rust_udp::protocol::Packet;

use std::env;

struct RoomState {
    game_id: u64,
    board: Board,
    server_seq: u32,
    x: Option<ClientSlot>,
    o: Option<ClientSlot>,
    last_activity: Instant,
}

struct ClientSlot {
    client_id: u64,
    addr: SocketAddr,
    player: Mark,
    last_join_nonce: u64,
    last_client_seq_seen: u32,
    session_token: u64,
}

impl RoomState {
    fn new(game_id: u64) -> Self {
        Self {
            game_id,
            board: Board::new(),
            server_seq: 0,
            x: None,
            o: None,
            last_activity: Instant::now(),
        }
    }

    fn find_client_mut(&mut self, client_id: u64) -> Option<&mut ClientSlot> {
        if let Some(x) = self.x.as_mut() {
            if x.client_id == client_id {
                return Some(x);
            }
        }
        if let Some(o) = self.o.as_mut() {
            if o.client_id == client_id {
                return Some(o);
            }
        }
        None
    }

    fn upsert_client(
        &mut self,
        src: SocketAddr,
        client_id: u64,
        client_nonce: u64,
    ) -> Option<Mark> {
        if let Some(x) = self.x.as_mut() {
            if x.client_id == client_id {
                x.addr = src;
                x.last_join_nonce = client_nonce;
                return Some(Mark::X);
            }
        }
        if let Some(o) = self.o.as_mut() {
            if o.client_id == client_id {
                o.addr = src;
                o.last_join_nonce = client_nonce;
                return Some(Mark::O);
            }
        }

        if self.x.is_none() {
            self.x = Some(ClientSlot {
                client_id,
                addr: src,
                player: Mark::X,
                last_join_nonce: client_nonce,
                last_client_seq_seen: 0,
                session_token: gen_id(),
            });
            return Some(Mark::X);
        }

        if self.o.is_none() {
            self.o = Some(ClientSlot {
                client_id,
                addr: src,
                player: Mark::O,
                last_join_nonce: client_nonce,
                last_client_seq_seen: 0,
                session_token: gen_id(),
            });
            return Some(Mark::O);
        }
        None
    }

    fn broadcast_snapshot(&self, socket: &UdpSocket) {
        let snap = Packet::StateSnapshot {
            game_id: self.game_id,
            server_seq: self.server_seq,
            board: self.board.cells,
            current_turn: self.board.current_turn,
            status: self.board.status,
        };

        if let Some(x) = &self.x {
            send_packet(socket, x.addr, &snap);
        }

        if let Some(o) = &self.o {
            send_packet(socket, o.addr, &snap);
        }
    }
}

fn gen_id() -> u64 {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    t ^ ((std::process::id() as u64) << 32)
}

fn send_packet(socket: &UdpSocket, addr: SocketAddr, packet: &Packet) {
    if let Ok(bytes) = serde_json::to_vec(packet) {
        let _ = socket.send_to(&bytes, addr);
    }
}

fn parse_args() -> (SocketAddr, u64) {
    let mut bind = "0.0.0.0:4000".to_string();
    let mut room_ttl_secs: u64 = 900;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bind" => {
                if let Some(v) = args.next() {
                    bind = v;
                }
            }
            "--room-ttl-secs" => {
                if let Some(v) = args.next() {
                    if let Ok(parsed) = v.parse::<u64>() {
                        room_ttl_secs = parsed;
                    }
                }
            }
            _ => {}
        }
    }
    let bind_addr = bind.parse::<SocketAddr>().expect("invalid --bind address");
    (bind_addr, room_ttl_secs)
}

fn main() {
    let (bind_addr, room_ttl_secs) = parse_args();
    let socket = UdpSocket::bind(bind_addr).expect("failed to bind relay socket");
    socket
        .set_nonblocking(true)
        .expect("failed to set_nonblocking");
    println!("relay listening on {bind_addr}");

    let mut buf = [0u8; 4096];
    let mut rooms: HashMap<String, RoomState> = HashMap::new();
    let mut game_to_room: HashMap<u64, String> = HashMap::new();
    let mut next_cleanup = Instant::now() + Duration::from_secs(5);

    loop {
        match socket.recv_from(&mut buf) {
            Ok((amt, src)) => {
                let packet = match serde_json::from_slice::<Packet>(&buf[..amt]) {
                    Ok(p) => p,
                    Err(_) => continue,
                };

                match packet {
                    Packet::Join {
                        room_code,
                        client_id,
                        client_nonce,
                    } => {
                        let room = rooms.entry(room_code.clone()).or_insert_with(|| {
                            let gid = gen_id();
                            game_to_room.insert(gid, room_code.clone());
                            RoomState::new(gid)
                        });
                        room.last_activity = Instant::now();

                        let Some(player) = room.upsert_client(src, client_id, client_nonce) else {
                            send_packet(
                                &socket,
                                src,
                                &Packet::JoinRejected {
                                    reason: "Room is full".to_string(),
                                },
                            );
                            continue;
                        };

                        let slot = room
                            .find_client_mut(client_id)
                            .expect("slot just inserted/updated");
                        let token = slot.session_token;

                        send_packet(
                            &socket,
                            src,
                            &Packet::AssignPlayer {
                                game_id: room.game_id,
                                client_id,
                                session_token: token,
                                client_nonce,
                                player,
                            },
                        );
                        room.broadcast_snapshot(&socket);
                    }
                    Packet::MoveIntent {
                        game_id,
                        client_id,
                        session_token,
                        client_seq,
                        row,
                        col,
                    } => {
                        let Some(room_key) = game_to_room.get(&game_id).cloned() else {
                            continue;
                        };
                        let Some(room) = rooms.get_mut(&room_key) else {
                            continue;
                        };

                        room.last_activity = Instant::now();

                        let (player, peer_addr) = {
                            let Some(peer) = room.find_client_mut(client_id) else {
                                continue;
                            };

                            // NAT rebinding tolerance
                            if peer.addr != src {
                                peer.addr = src;
                            }

                            if session_token != peer.session_token {
                                continue; // reject spoof/hijack
                            }

                            // dedupe/stale protection
                            if client_seq <= peer.last_client_seq_seen {
                                continue;
                            }

                            peer.last_client_seq_seen = client_seq;
                            (peer.player, peer.addr)
                        };

                        let r = row as usize;
                        let c = col as usize;

                        if validate_move(&room.board, r, c, player) {
                            apply_move(&mut room.board, r, c, player);
                            room.server_seq = room.server_seq.saturating_add(1);
                            room.broadcast_snapshot(&socket);
                        } else {
                            send_packet(
                                &socket,
                                peer_addr,
                                &Packet::MoveRejected {
                                    game_id,
                                    client_id,
                                    client_seq,
                                    reason: "Invalid move".to_string(),
                                    server_seq: room.server_seq,
                                },
                            );
                        }
                    }
                    _ => {}
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(_) => {}
        }
        if Instant::now() >= next_cleanup {
            let ttl = Duration::from_secs(room_ttl_secs);

            let expired: Vec<String> = rooms
                .iter()
                .filter_map(|(k, room)| {
                    if room.last_activity.elapsed() > ttl {
                        Some(k.clone())
                    } else {
                        None
                    }
                })
                .collect();
            for room_key in expired {
                if let Some(room) = rooms.remove(&room_key) {
                    game_to_room.remove(&room.game_id);
                    println!("cleaned room={room_key} game_id={}", room.game_id);
                }
            }
            next_cleanup = Instant::now() + Duration::from_secs(5);
        }
        thread::sleep(Duration::from_millis(1));
    }
}
