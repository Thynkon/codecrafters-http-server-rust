use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

use regex::Regex;

mod http_methods;
mod http_response;
mod http_status;

use http_methods::*;
use http_response::*;
use http_status::*;

const LISTENING_ADDR: &str = "127.0.0.1";
const LISTENING_PORT: u32 = 4221;

fn request_handler(route: &str, response: &mut HttpResponse) {
    if route == "/" {
        response.set_code(HttpStatus::Ok);
    } else if route.starts_with("/echo") {
        let res = route.replace("/echo/", "");
        response.add_header(HttpHeader::new(
            HttpHeaderName::ContentType,
            "text/plain".to_string(),
        ));
        response.add_header(HttpHeader::new(HttpHeaderName::ContentLength, res.len()));
        response.set_body(res.as_bytes());
    } else {
        response.set_code(HttpStatus::NotFound);
    }
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind(format!("{}:{}", LISTENING_ADDR, LISTENING_PORT)).unwrap();
    let route_regex = Regex::new(r"^(?P<method>[A-Z]+) (?P<route>\S+) HTTP").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buffer = [0; 512];
                let _bytes_read = stream.read(&mut buffer).unwrap();

                let buffer_str = String::from_utf8_lossy(&buffer);
                let mut route: Option<String> = None;
                let mut http_response = HttpResponse::new();

                if let Some(caps) = route_regex.captures(&buffer_str) {
                    let method_str = &caps["method"];
                    route = Some(caps["route"].to_string());

                    if HttpMethod::from_str(method_str).is_none() {
                        http_response.set_code(HttpStatus::MethodNotAllowed);
                    }
                }

                if let Some(r) = route {
                    request_handler(&r, &mut http_response);
                }

                stream
                    .write_all(http_response.to_string().as_bytes())
                    .unwrap();

                println!("accepted new connection");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
