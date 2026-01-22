use eframe::{egui, App};
use eframe::NativeOptions;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

struct ChatApp {
    messages: Arc<Mutex<Vec<String>>>,
    input: String,
    username: String,
    last_sent_nick: Option<String>,
    users: Vec<String>,
    tx_to_server: Option<Sender<String>>,
    rx_from_server: Receiver<String>,
}

impl ChatApp {
    fn new() -> Self {
        let server_addr = std::env::var("SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:4000".to_string());
        let messages = Arc::new(Mutex::new(vec![]));
        let (tx_to_server, rx_to_server) = mpsc::channel::<String>();
        let (tx_from_server, rx_from_server) = mpsc::channel::<String>();

        let messages_thread = messages.clone();

        let server_addr_clone = server_addr.clone();
        thread::spawn(move || {
            match TcpStream::connect(&server_addr_clone) {
                Ok(stream) => {
                    tx_from_server
                        .send(format!("Connected to server at {}", &server_addr_clone))
                        .ok();

                    let write_stream = match stream.try_clone() {
                        Ok(s) => s,
                        Err(e) => {
                            tx_from_server
                                .send(format!("Failed to clone stream for writing: {}", e))
                                .ok();
                            return;
                        }
                    };

                    let writer_handle = thread::spawn(move || {
                        let mut writer = write_stream;
                        while let Ok(msg) = rx_to_server.recv() {
                            // Ensure newline
                            let to_send = if msg.ends_with('\n') {
                                msg
                            } else {
                                format!("{}\n", msg)
                            };
                            if let Err(e) = writer.write_all(to_send.as_bytes()) {
                                eprintln!("Error writing to server: {}", e);
                                break;
                            }
                        }
                    });

                    let reader = BufReader::new(stream);
                    for line in reader.lines() {
                        match line {
                            Ok(l) => {
                                if tx_from_server.send(l.clone()).is_err() {
                                    break;
                                }
                            }
                            Err(e) => {
                                let _ = tx_from_server.send(format!("Error reading from server: {}", e));
                                break;
                            }
                        }
                    }

                    let _ = writer_handle.join();

                    let _ = tx_from_server.send("Connection closed".to_string());
                }
                Err(e) => {
                    let _ = tx_from_server.send(format!("Failed to connect: {}", e));
                }
            }

            let _ = messages_thread.lock().map(|mut m| m.push("Reader thread exiting".to_string()));
        });

        Self {
            messages,
            input: String::new(),
            username: "anon".to_string(),
            last_sent_nick: None,
            users: Vec::new(),
            tx_to_server: Some(tx_to_server),
            rx_from_server,
        }
    }
}

impl App for ChatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.rx_from_server.try_recv() {
            if let Some(rest) = msg.strip_prefix("USERLIST: ") {
                let parsed: Vec<String> = if rest.trim().is_empty() {
                    Vec::new()
                } else {
                    rest.split(',').map(|s| s.trim().to_string()).collect()
                };
                self.users = parsed;
            } else {
                if let Ok(mut m) = self.messages.lock() {
                    m.push(msg);
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Chat");

            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut self.username);
            });

            egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                if let Ok(m) = self.messages.lock() {
                    for msg in m.iter() {
                        ui.label(msg);
                    }
                }
            });

            ui.horizontal(|ui| {
                let enter_pressed = ui
                    .add_sized([400.0, 24.0], egui::TextEdit::singleline(&mut self.input))
                    .lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                let username_trim = self.username.trim().to_string();
                let message_trim = self.input.trim().to_string();
                let can_send = !username_trim.is_empty() && !message_trim.is_empty();

                let btn = ui.add_enabled(can_send, egui::Button::new("Send"));
                if !can_send {
                    btn.clone().on_hover_text("Provide a name and a non-empty message to enable Send");
                }

                let send_clicked = btn.clicked() || (enter_pressed && can_send);

                if send_clicked {
                    if let Some(tx) = &self.tx_to_server {
                        if self.last_sent_nick.as_deref() != Some(username_trim.as_str()) {
                            let _ = tx.send(format!("/nick {}", username_trim));
                            self.last_sent_nick = Some(username_trim.clone());
                        }

                        let _ = tx.send(message_trim.clone());
                        if let Ok(mut m) = self.messages.lock() {
                            m.push(format!("Me ({}): {}", self.username.trim(), message_trim));
                        }
                        self.input.clear();
                    }
                }
            });
        });

        egui::SidePanel::right("user_list_panel").resizable(false).show(ctx, |ui| {
            ui.heading("Users");
            ui.separator();
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for user in self.users.iter() {
                    ui.label(user);
                }
            });
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn main() {
    let options = NativeOptions::default();
    let _ = eframe::run_native("Chat GUI", options, Box::new(|_cc| Box::new(ChatApp::new())));
}
