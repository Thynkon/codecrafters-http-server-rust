use core::fmt;
use std::str::FromStr;

use crate::{
    http_methods::HttpMethod,
    http_response::{HttpHeader, HTTP_DELIMITER},
};

pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub version: String,
    pub headers: Vec<HttpHeader>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn get_header(&self, header: &str) -> Option<&HttpHeader> {
        self.headers
            .iter()
            .find(|h| h.get_key().to_string() == header)
    }

    pub fn must_close(&self) -> bool {
        let r = match self.get_header("Connection") {
            Some(h) => h.get_value().to_lowercase() == "close",
            None => false,
        };

        r
    }
}

impl FromStr for HttpRequest {
    type Err = ();

    fn from_str(str: &str) -> Result<Self, ()> {
        let mut lines = str.split(HTTP_DELIMITER);
        let request_line = lines.next().ok_or(())?;
        let mut parts = request_line.split_whitespace();
        let method: _ = parts.next().ok_or(())?.parse()?;
        let path = parts.next().ok_or(())?.to_string();
        let version = parts.next().ok_or(())?.to_string();

        // Parse headers
        let mut headers = Vec::new();
        for line in lines.by_ref() {
            if line.is_empty() {
                break; // End of headers
            }
            let header = line.parse::<HttpHeader>()?;
            headers.push(header);
        }

        // Remaining lines (after headers) are body
        let body: Vec<u8> = lines
            .collect::<Vec<&str>>()
            .join(HTTP_DELIMITER)
            .into_bytes();

        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
        })
    }
}

impl fmt::Display for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} {} {} {}",
            self.method, self.path, self.version, HTTP_DELIMITER
        )?;

        for header in &self.headers {
            write!(f, "{}", header)?;
        }

        write!(f, "{}", HTTP_DELIMITER)?;

        match std::str::from_utf8(&self.body) {
            Ok(text) => write!(f, "{}", text),
            Err(_) => {
                for byte in &self.body {
                    write!(f, "{:02x}", byte)?;
                }
                Ok(())
            }
        }
    }
}
