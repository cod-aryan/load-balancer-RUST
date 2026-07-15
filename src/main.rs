use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use colored::*;

struct LoadBalancer {
    backends: Vec<&'static str>,
    current_index: usize,
}

fn main() {
    println!("{}", "===============================================".magenta());
    println!("{}", "   ⚡ load-balancer-RUST: High-Performance Load Balancer ⚡   ".bold().cyan());
    println!("{}", "===============================================".magenta());

    let lb = Arc::new(Mutex::new(LoadBalancer {
        backends: vec!["127.0.0.1:8001", "127.0.0.1:8002", "127.0.0.1:8003"],
        current_index: 0,
    }));

    let listen_address = "127.0.0.1:8080";
    let listener = match TcpListener::bind(listen_address) {
        Ok(l) => {
            println!("{} Listening on {}", " [SUCCESS] ".bold().black().on_green(), listen_address.green());
            l
        }
        Err(e) => {
            eprintln!("{} Failed to bind port 8080: {}", " [CRITICAL] ".bold().black().on_red(), e);
            return;
        }
    };

    println!("{}\n", "Waiting for incoming HTTP requests...".dimmed());

    for stream in listener.incoming() {
        match stream {
            Ok(client_stream) => {
                let lb_clone = Arc::clone(&lb);

                // Handle each connection concurrently in a new thread
                thread::spawn(move || {
                    if let Err(e) = proxy_connection(client_stream, lb_clone) {
                        eprintln!("{} Connection proxy error: {}", " [ERROR] ".bold().red(), e);
                    }
                });
            }
            Err(e) => eprintln!("{} Failed to accept incoming stream: {}", " [WARN] ".bold().yellow(), e),
        }
    }
}

fn proxy_connection(mut client_stream: TcpStream, lb: Arc<Mutex<LoadBalancer>>) -> std::io::Result<()> {
    // Round-robin selection
    let target_backend = {
        let mut data = lb.lock().unwrap();
        let backend = data.backends[data.current_index];
        data.current_index = (data.current_index + 1) % data.backends.len();
        backend
    };

    println!("{} Routing incoming request → {}", " [ROUTE] ".bold().blue(), target_backend.yellow());

    let mut backend_stream = TcpStream::connect(target_backend)?;

    // Read request from client and forward to backend
    let mut buffer = [0; 8192];
    let bytes_read = client_stream.read(&mut buffer)?;
    
    if bytes_read == 0 {
        return Ok(()); 
    }

    backend_stream.write_all(&buffer[..bytes_read])?;
    backend_stream.flush()?;

    // Stream response chunks from backend back to client
    let mut response_buffer = [0; 8192];
    loop {
        let bytes_written = backend_stream.read(&mut response_buffer)?;
        if bytes_written == 0 {
            break; 
        }
        client_stream.write_all(&response_buffer[..bytes_written])?;
    }
    client_stream.flush()?;

    println!("{} Successfully proxied transaction.", " [DONE] ".bold().green());
    Ok(())
}