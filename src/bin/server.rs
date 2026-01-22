use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::HashMap;

fn broadcast_userlist(peers: &mut HashMap<String, (TcpStream, Option<String>)>) {
    let mut names: Vec<String> = vec![];
    for (peer_id, (_stream, name)) in peers.iter() {
        if let Some(n) = name {
            names.push(n.clone());
        } else {
            names.push(peer_id.clone());
        }
    }
    let list = format!("USERLIST: {}\n", names.join(","));
    let mut remove: Vec<String> = Vec::new();
    for (peer_id, (stream, _)) in peers.iter_mut() {
        if let Err(e) = stream.write_all(list.as_bytes()) {
            eprintln!("Error sending userlist to {}: {}", peer_id, e);
            remove.push(peer_id.clone());
        }
    }
    for r in remove.iter() {
        peers.remove(r);
    }
}

fn handle_client(id: String, stream: TcpStream, peers: Arc<Mutex<HashMap<String, (TcpStream, Option<String>)>>>) {
    println!("Client connected: {}", id);

    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to clone stream for {}: {}", id, e);
            return;
        }
    });

    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!("Client {} disconnected", id);
                break;
            }
            Ok(_) => {
                let msg = line.trim_end().to_string();
                println!("Received from {}: {}", id, msg);

                if msg.starts_with("/nick ") {
                    let newnick = msg[6..].trim().to_string();
                    if let Ok(mut map) = peers.lock() {
                        if let Some(entry) = map.get_mut(&id) {
                            entry.1 = Some(newnick.clone());
                        }
                        broadcast_userlist(&mut map);
                    }
                    continue;
                }

                let mut remove: Vec<String> = Vec::new();
                if let Ok(mut map) = peers.lock() {
                    let sender_name = map.get(&id).and_then(|(_, n)| n.clone()).unwrap_or(id.clone());
                    let body = if msg.starts_with(&format!("{}: ", sender_name)) {
                        msg[sender_name.len() + 2 ..].trim_start().to_string()
                    } else if msg.starts_with(&format!("{}:", sender_name)) {
                        msg[sender_name.len() + 1 ..].trim_start().to_string()
                    } else {
                        msg.clone()
                    };
                    let broadcast = format!("{}: {}\n", sender_name, body);

                    for (peer_id, (peer_stream, _)) in map.iter_mut() {
                        if peer_id == &id {
                            continue;
                        }
                        if let Err(e) = peer_stream.write_all(broadcast.as_bytes()) {
                            eprintln!("Error sending to {}: {}", peer_id, e);
                            remove.push(peer_id.clone());
                        }
                    }

                    for rid in remove.iter() {
                        map.remove(rid);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error reading from {}: {}", id, e);
                break;
            }
        }
    }

    if let Ok(mut map) = peers.lock() {
        map.remove(&id);
        broadcast_userlist(&mut map);
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:4000")?;
    println!("Server listening on 0.0.0.0:4000 (LAN)");

    let peers: Arc<Mutex<HashMap<String, (TcpStream, Option<String>)>>> = Arc::new(Mutex::new(HashMap::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let peer_addr = match stream.peer_addr() {
                    Ok(p) => p.to_string(),
                    Err(_) => "unknown".to_string(),
                };

                if let Ok(mut map) = peers.lock() {
                    match stream.try_clone() {
                        Ok(clone) => {
                            map.insert(peer_addr.clone(), (clone, None));
                            // send an updated userlist to everyone
                            broadcast_userlist(&mut map);
                        }
                        Err(e) => {
                            eprintln!("Failed to clone stream for peer list: {}", e);
                        }
                    }
                }

                let peers_clone = peers.clone();
                thread::spawn(move || handle_client(peer_addr, stream, peers_clone));
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }

    Ok(())
}
