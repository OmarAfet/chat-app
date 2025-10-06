use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread::{self},
};

type Clients = Arc<Mutex<Vec<TcpStream>>>;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:10101").unwrap();
    println!("Server listening on 127.0.0.1:10101");

    let clients: Clients = Arc::new(Mutex::new(Vec::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let clients_clone = Arc::clone(&clients);
                thread::spawn(move || {
                    handle_client(stream, clients_clone);
                });
            }
            Err(error) => {
                eprintln!("Connection failed: {}", error);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, clients: Clients) {
    let mut buffer = [0u8; 1024];
    let addr = stream.peer_addr().unwrap();
    println!("Client {} Connected.", addr);

    {
        let client_clone = stream.try_clone().unwrap();
        clients.lock().unwrap().push(client_clone);
    }

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                eprintln!("Client {} Disconnected.", addr);
                break;
            }
            Ok(n) => {
                let message = String::from_utf8_lossy(&buffer[..n]);
                let message = format!("[{}]: {}", addr, message);
                println!("{}", message);

                let mut clients_lock = clients.lock().unwrap();
                clients_lock.retain(|client| {
                    let mut client_clone = client.try_clone().unwrap();
                    client_clone.write_all(message.as_bytes()).is_ok()
                });
            }
            Err(error) => {
                eprintln!("Error reading from {}: {}", addr, error);
                break;
            }
        }
    }
}
