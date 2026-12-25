//! # Building a Single-Threaded Web Server

fn single_threaded_definition() {
	let n1 = r#"
	---
	pod: TCP
	- Transmission Control Protocol
	- Lower-level protocol that describes the details of how information gets from one server to another
	- Doesn’t specify what that information is

	pod: HTTP
	- Hypertext Transfer Protocol
	- Builds on top of TCP by defining the contents of the requests and responses

	pod: Port 7878
	- HTTP isn’t normally accepted on this port, so our server is unlikely to conflict with any other web server
	- 7878 is rust typed on a telephone

	pod: Networking
	- In networking, connecting to a port to listen to is known as “binding to a port.”

	pod: Stream
	- A single stream represents an open connection between the client and the server

	pod: Connection
	- Connection is the name for the full request and response process in which a client connects to the server, the server generates a response, and the server closes the connection

	pod: Connection Reset
	- The server isn’t currently sending back any data

	pod: HTTP Request
	- Method Request-URI HTTP-Version CRLF
	- headers CRLF
	- message-body

	pod: HTTP Response
	- HTTP-Version Status-Code Reason-Phrase CRLF
	- headers CRLF
	- message-body

	pod: CRLF
	- Carriage Return and Line Feed, which are terms from the typewriter days
	---"#;
	println!("{n1}");
}

fn single_threaded_() {
	let n1 = r#"
	---
	pod:
	---"#;
	println!("{n1}");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_single_threaded_definition() {
		single_threaded_definition();
	}
}
