#![allow(unused)]

use std::net::{TcpListener, TcpStream};
use std::thread;
use web_server_multi_threaded::{ThreadPool, handle_connection};

fn main() {
    let addr: &str = "127.0.0.1:7878";
    let listener: TcpListener = TcpListener::bind(addr).unwrap();
    println!(" > main: addr: {addr}");

    let pool = ThreadPool::new(4);

    for stream in listener.incoming().take(10) {
        let stream: TcpStream = stream.unwrap();
        pool.execute(|| handle_connection(stream));
    }

    println!(" > main: shutting down.");
}

fn main_v1() {
    let addr: &str = "127.0.0.1:7878";
    let listener: TcpListener = TcpListener::bind(addr).unwrap();
    println!(" > main: addr: {addr}");

    for stream in listener.incoming() {
        let stream: TcpStream = stream.unwrap();

        // Spawning a new thread for each request (without any limit)
        thread::spawn(|| handle_connection(stream));
    }
}
