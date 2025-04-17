use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

use regex::Regex;

mod http_status;

const HTTP_VERSION: &str = "1.1";

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    let route_regex = Regex::new(r"(GET|POST|PATCH|UPDATE|DELETE)\ (?<route>.*)\ HTTP").unwrap();
    let mut status_code = http_status::HttpStatus::Ok;

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buffer = [0; 512];
                let _bytes_read = stream.read(&mut buffer).unwrap();

                let buffer_str = String::from_utf8_lossy(&buffer);
                let mut route: Option<String> = None;

                if let Some(caps) = route_regex.captures(&buffer_str) {
                    route = Some(caps["route"].to_string());
                }

                if let Some(r) = route {
                    if r != "/" {
                        status_code = http_status::HttpStatus::NotFound;
                    }
                }

                let response = format!(
                    "HTTP/{} {} {}\r\n\r\n",
                    HTTP_VERSION,
                    status_code.code(),
                    status_code.reason()
                );
                stream.write_all(response.as_bytes()).unwrap();

                println!("accepted new connection");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
