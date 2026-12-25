#![allow(unused)]

use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

pub fn handle_connection(mut stream: TcpStream) {
    let buf_reader: BufReader<&TcpStream> = BufReader::new(&stream);
    let request_line: String = buf_reader.lines().next().unwrap().unwrap();
    println!(" > func: request: {request_line}");

    let (status_line, filename): (&str, &str) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1. 200 OK", "resources/200.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "resources/404.html")
    };
    let contents: String = fs::read_to_string(filename).unwrap();
    let length: usize = contents.len();
    let response: String = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    println!(" > func: response: {status_line}");

    stream.write_all(response.as_bytes()).unwrap();
}

pub fn handle_connection_v1(mut stream: TcpStream) {
    let buf_reader: BufReader<&TcpStream> = BufReader::new(&stream);
    /*
    let request: Vec<String> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();
    println!(" > func: request: {request:#?}");
     */
    let request_line: String = buf_reader.lines().next().unwrap().unwrap();
    println!(" > func: request: {request_line}");

    if request_line == "GET / HTTP/1.1" {
        ok_response_v1(&mut stream);
    } else {
        not_found_response_v1(&mut stream);
    }
}

fn ok_response_v1(stream: &mut TcpStream) {
    let status_line: &str = "HTTP/1.1. 200 OK";
    let contents: String = fs::read_to_string("resources/200.html").unwrap();
    let length: usize = contents.len();
    let response: String = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    println!(" > func: response: {status_line}");
    stream.write_all(response.as_bytes()).unwrap();
}

fn not_found_response_v1(stream: &mut TcpStream) {
    let status_line: &str = "HTTP/1.1 404 NOT FOUND";
    let contents: String = fs::read_to_string("resources/404.html").unwrap();
    let length: usize = contents.len();
    let response: String = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
}
