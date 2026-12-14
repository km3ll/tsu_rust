//! # Streams: Futures in Sequence

use trpl::StreamExt;

fn streams_futures() {
	let n1 = r#"
	---
	pod: Streams
	- A Stream is like an asynchronous form of iteration
	- Items becoming available in a queue
	- Data arriving over the network over time
	- Chunks of data being pulled incrementally from the filesystem when the full data set is too large for the computer’s memory

	trait: `StreamExt`
	- Short for `Extension`
	- Common pattern for extending one trait with another
	---"#;
	println!("{n1}");

	println!("Streams");

	trpl::block_on(async {
		let values = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
		let iter = values.iter().map(|n| n * 2);
		println!(" > async: iter: {iter:?}");

		let mut stream = trpl::stream_from_iter(iter);
		println!(" > async: stream: {stream:?}");

		println!(" > async: while-loop");
		while let Some(value) = stream.next().await {
			println!("   > {value}");
		}
	});

	println!(" > main");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn run_streams_futures() {
		streams_futures();
	}
}
