use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let addr = env::args().nth(1).or_else(|| std::env::var("SERVER_ADDR").ok()).unwrap_or_else(|| "127.0.0.1:4000".to_string());
    let mut stream = TcpStream::connect(&addr)?;
    println!("Connected to server at {}", addr);

    let mut read_stream = stream.try_clone()?;
    std::thread::spawn(move || {
        let mut reader = BufReader::new(read_stream);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    println!("Server closed connection");
                    break;
                }
                Ok(_) => {
                    print!("[server] {}", line);
                }
                Err(e) => {
                    eprintln!("Error reading from server: {}", e);
                    break;
                }
            }
        }
    });

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let to_send = format!("{}\n", line);
        stream.write_all(to_send.as_bytes())?;
    }

    Ok(())
}
