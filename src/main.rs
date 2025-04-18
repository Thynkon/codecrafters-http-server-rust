use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

use regex::Regex;
use std::str::FromStr;

mod http_methods;
mod http_response;
mod http_resquest;
mod http_status;

use http_methods::*;
use http_response::*;
use http_resquest::*;
use http_status::*;

const LISTENING_ADDR: &str = "127.0.0.1";
const LISTENING_PORT: u32 = 4221;

fn index_handler(_request: &HttpRequest, response: &mut HttpResponse) {
    response.set_code(HttpStatus::Ok);
}

fn echo_handler(request: &HttpRequest, response: &mut HttpResponse) {
    let content = request.path.strip_prefix("/echo/").unwrap_or("");
    response.add_header(HttpHeader::new(
        HttpHeaderName::ContentType,
        "text/plain".to_string(),
    ));
    response.add_header(HttpHeader::new(
        HttpHeaderName::ContentLength,
        content.len(),
    ));
    response.set_body(content.as_bytes());
}

fn user_agent_handler(request: &HttpRequest, response: &mut HttpResponse) {
    let content = request.get_header("User-Agent");
    match content {
        Some(header) => {
            let res = header.get_value();
            response.add_header(HttpHeader::new(
                HttpHeaderName::ContentType,
                "text/plain".to_string(),
            ));
            response.add_header(HttpHeader::new(HttpHeaderName::ContentLength, res.len()));
            response.set_body(res.as_bytes());
        }
        None => {
            response.set_code(HttpStatus::BadRequest);
        }
    };
}

fn request_handler(request: &HttpRequest) -> HttpResponse {
    let mut response = HttpResponse::new();

    println!("{}", request);

    if request.path == "/" {
        index_handler(request, &mut response);
    } else if request.path.starts_with("/echo") {
        echo_handler(request, &mut response);
    } else if request.path == "/user-agent" {
        user_agent_handler(request, &mut response);
    } else {
        response.set_code(HttpStatus::NotFound);
    }

    response
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind(format!("{}:{}", LISTENING_ADDR, LISTENING_PORT)).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buffer = [0; 512];
                let _bytes_read = stream.read(&mut buffer).unwrap();

                let buffer_str = String::from_utf8_lossy(&buffer).to_string();

                match HttpRequest::from_str(&buffer_str) {
                    Ok(request) => {
                        let http_response = request_handler(&request);
                        let response_str = http_response.to_string();
                        stream.write_all(response_str.as_bytes()).unwrap();
                    }
                    Err(_) => {
                        let mut bad_request = HttpResponse::new();
                        bad_request.set_code(HttpStatus::BadRequest);
                        let response_str = bad_request.to_string();
                        stream.write_all(response_str.as_bytes()).unwrap();
                    }
                }

                println!("accepted new connection");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
