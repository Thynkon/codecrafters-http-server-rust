use async_std::{net::TcpStream, prelude::*};
use flate2::write::GzEncoder;
use flate2::Compression;
use futures::stream::StreamExt;

use async_std::net::TcpListener;
use http_methods::HttpMethod;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use std::{env, str};

mod http_methods;
mod http_response;
mod http_resquest;
mod http_status;

use http_response::*;
use http_resquest::*;
use http_status::*;

const LISTENING_ADDR: &str = "127.0.0.1";
const LISTENING_PORT: u32 = 4221;
static SUPPORTED_ENCODINGS: [&str; 1] = ["gzip"];

fn index_handler(_request: &HttpRequest, response: &mut HttpResponse) {
    response.set_code(HttpStatus::Ok);
}

fn echo_handler(request: &HttpRequest, response: &mut HttpResponse) {
    let mut content = request.path.strip_prefix("/echo/").unwrap_or("");
    response.add_header(HttpHeader::new(
        HttpHeaderName::ContentType,
        "text/plain".to_string(),
    ));

    if let Some(header) = request.get_header("Accept-Encoding") {
        let header_value = header.get_value();
        let requested_encodings = header_value.split(", ");
        for encoding in requested_encodings {
            if SUPPORTED_ENCODINGS.contains(&encoding) {
                let mut e = GzEncoder::new(Vec::new(), Compression::default());
                e.write_all(content.as_bytes());
                response.add_header(HttpHeader::new(
                    HttpHeaderName::ContentEncoding,
                    encoding.to_owned(),
                ));
                let compressed_body = e.finish().unwrap();

                response.add_header(HttpHeader::new(
                    HttpHeaderName::ContentLength,
                    compressed_body.len(),
                ));

                response.set_body(compressed_body);
                return;
            }
        }
    }

    response.add_header(HttpHeader::new(
        HttpHeaderName::ContentLength,
        content.len(),
    ));
    response.set_body(content.as_bytes().to_vec());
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
            response.set_body(res.as_bytes().to_vec());
        }
        None => {
            response.set_code(HttpStatus::BadRequest);
        }
    };
}

fn file_handler(request: &HttpRequest, response: &mut HttpResponse, base_dir: &str) {
    let file_name = request.path.strip_prefix("/files/").unwrap_or("");
    let binding = base_dir.to_owned() + file_name;
    let path = Path::new(&binding);

    if request.method == HttpMethod::Get {
        println!("Path: {}, filename: {}", path.to_str().unwrap(), file_name);

        if !path.exists() {
            response.set_code(HttpStatus::NotFound);
            return;
        }

        let mut file = File::open(path).unwrap();

        response.add_header(HttpHeader::new(
            HttpHeaderName::ContentType,
            "application/octet-stream".to_string(),
        ));

        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).unwrap();

        response.add_header(HttpHeader::new(HttpHeaderName::ContentLength, buffer.len()));
        response.set_body(buffer);
    } else if request.method == HttpMethod::Post {
        let mut file = File::create(path).unwrap();

        file.write_all(request.body.as_slice());
        response.set_code(HttpStatus::Created);
    }
}

fn request_handler(request: &HttpRequest, base_dir: &Option<String>) -> HttpResponse {
    let mut response = HttpResponse::new();

    println!("{}", request);

    if request.path == "/" {
        index_handler(request, &mut response);
    } else if request.path.starts_with("/echo") {
        echo_handler(request, &mut response);
    } else if request.path.starts_with("/files") {
        file_handler(request, &mut response, &base_dir.clone().unwrap());
    } else if request.path == "/user-agent" {
        user_agent_handler(request, &mut response);
    } else {
        response.set_code(HttpStatus::NotFound);
    }

    response
}

async fn handle_connection(mut stream: TcpStream, base_dir: Arc<Option<String>>) {
    let mut buffer = [0; 1024];

    loop {
        let nb_read = match stream.read(&mut buffer).await {
            Ok(0) => {
                // Client closed connection
                break;
            }
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error reading from stream: {:?}", e);
                break;
            }
        };

        let s = match std::str::from_utf8(&buffer[..nb_read]) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("Invalid UTF-8 received");
                break;
            }
        };

        match HttpRequest::from_str(s) {
            Ok(request) => {
                let http_response = request_handler(&request, &base_dir);
                let response_str = http_response.to_string();
                if let Err(e) = stream.write_all(response_str.as_bytes()).await {
                    eprintln!("Error writing response: {:?}", e);
                    break;
                }
                if let Err(e) = stream.write_all(&http_response.get_body()).await {
                    eprintln!("Error writing body: {:?}", e);
                    break;
                }
                if let Err(e) = stream.flush().await {
                    eprintln!("Error flushing stream: {:?}", e);
                    break;
                }

                if request.must_close() {
                    break;
                }
            }
            Err(_) => {
                let mut bad_request = HttpResponse::new();
                bad_request.set_code(HttpStatus::BadRequest);
                let response_str = bad_request.to_string();
                if let Err(_) = stream.write_all(response_str.as_bytes()).await {
                    break;
                }
                let _ = stream.flush().await;
                break;
            }
        }
    }

    // loop {
    //     let nb_read = match stream.read(&mut buffer).await {
    //         Ok(0) => {
    //             // Client closed connection
    //             break;
    //         }
    //         Ok(n) => n,
    //         Err(e) => {
    //             eprintln!("Error reading from stream: {:?}", e);
    //             break;
    //         }
    //     };
    //
    //     let s = match std::str::from_utf8(&buffer[..nb_read]) {
    //         Ok(s) => s,
    //         Err(_) => {
    //             eprintln!("Invalid UTF-8 received");
    //             break;
    //         }
    //     };
    // // let nb_read = stream.read(&mut buffer).await.unwrap();
    //
    // let s = std::str::from_utf8(&buffer[..nb_read]).unwrap();
    // match HttpRequest::from_str(s) {
    //     Ok(request) => {
    //         let http_response = request_handler(&request, &base_dir);
    //         let response_str = http_response.to_string();
    //         stream.write_all(response_str.as_bytes()).await.unwrap();
    //         stream.write_all(&http_response.get_body()).await.unwrap();
    //         stream.flush().await.unwrap();
    //     }
    //     Err(_) => {
    //         let mut bad_request = HttpResponse::new();
    //         bad_request.set_code(HttpStatus::BadRequest);
    //         let response_str = bad_request.to_string();
    //         stream.write_all(response_str.as_bytes()).await.unwrap();
    //         stream.flush().await.unwrap();
    //     }
    // }
}

#[async_std::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let mut args = env::args();
    let _program = args.next();

    let mut directory: Option<String> = None;

    while let Some(arg) = args.next() {
        if arg == "--directory" {
            if let Some(dir_value) = args.next() {
                directory = Some(dir_value);
            }
        }
    }

    let directory = Arc::new(directory);

    let listener = TcpListener::bind(format!("{}:{}", LISTENING_ADDR, LISTENING_PORT))
        .await
        .unwrap();

    listener
        .incoming()
        .for_each_concurrent(None, move |tcp_stream| {
            let directory = Arc::clone(&directory);
            async move {
                let tcp_stream = tcp_stream.unwrap();
                handle_connection(tcp_stream, directory).await;
            }
        })
        .await;
}
