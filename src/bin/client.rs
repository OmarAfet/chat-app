use std::{
    io::{self, Read, Write},
    net::TcpStream,
    thread,
};

fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:10101").unwrap();
    let mut stream_clone = stream.try_clone().unwrap();

    thread::spawn(move || {
        let mut buffer = [0u8; 1024];
        loop {
            match stream_clone.read(&mut buffer) {
                Ok(0) => {
                    eprintln!("Server disconnected.");
                    std::process::exit(0);
                }
                Ok(n) => {
                    let message = String::from_utf8_lossy(&buffer[..n]);
                    print!("\r{}", message);
                    io::stdout().flush().unwrap();
                }
                Err(error) => {
                    eprintln!("Failed to read from stream: {}", error);
                    std::process::exit(1);
                }
            }
        }
    });

    let stdin = io::stdin();
    loop {
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();

        stream.write_all(input.as_bytes()).unwrap();
    }
}
