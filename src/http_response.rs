use std::{fmt, str::FromStr};

use crate::http_status::HttpStatus;

pub const HTTP_VERSION: &str = "1.1";
pub const HTTP_DELIMITER: &str = "\r\n";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HttpHeaderName {
    ContentType,
    ContentEncoding,
    ContentLength,
    Server,
    Date,
    Connection,
    CacheControl,
    Accept,
    AcceptEncoding,
    UserAgent,
    Host,
    Authorization,
    Location,
    SetCookie,
    Custom(String), // fallback for unknown headers
}

impl std::fmt::Display for HttpHeaderName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            HttpHeaderName::ContentType => "Content-Type",
            HttpHeaderName::ContentEncoding => "Content-Encoding",
            HttpHeaderName::ContentLength => "Content-Length",
            HttpHeaderName::Connection => "Connection",
            HttpHeaderName::Server => "Server",
            HttpHeaderName::Date => "Date",
            HttpHeaderName::Connection => "Connection",
            HttpHeaderName::CacheControl => "Cache-Control",
            HttpHeaderName::Accept => "Accept",
            HttpHeaderName::AcceptEncoding => "Accept-Encoding",
            HttpHeaderName::UserAgent => "User-Agent",
            HttpHeaderName::Host => "Host",
            HttpHeaderName::Authorization => "Authorization",
            HttpHeaderName::Location => "Location",
            HttpHeaderName::SetCookie => "Set-Cookie",
            HttpHeaderName::Custom(s) => s,
        };
        write!(f, "{}", name)
    }
}

pub struct HttpHeader {
    key: HttpHeaderName,
    value: Box<dyn fmt::Display>,
}

impl HttpHeader {
    pub fn new<T: fmt::Display + 'static>(key: HttpHeaderName, value: T) -> Self {
        Self {
            key,
            value: Box::new(value),
        }
    }

    pub fn get_key(&self) -> &HttpHeaderName {
        &self.key
    }

    pub fn get_value(&self) -> String {
        self.value.to_string()
    }
}

impl fmt::Display for HttpHeader {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}{}", self.key, self.value, HTTP_DELIMITER)
    }
}

pub struct HttpResponse {
    version: String,
    code: HttpStatus,
    headers: Vec<HttpHeader>,
    body: Vec<u8>,
}

impl FromStr for HttpHeader {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return Err(());
        }

        let name_str = parts[0].trim();
        let value_str = parts[1].trim();

        let key = match name_str.to_ascii_lowercase().as_str() {
            "content-type" => HttpHeaderName::ContentType,
            "content-encoding" => HttpHeaderName::ContentEncoding,
            "content-length" => HttpHeaderName::ContentLength,
            "connection" => HttpHeaderName::Connection,
            "server" => HttpHeaderName::Server,
            "date" => HttpHeaderName::Date,
            "connection" => HttpHeaderName::Connection,
            "cache-control" => HttpHeaderName::CacheControl,
            "accept" => HttpHeaderName::Accept,
            "accept-encoding" => HttpHeaderName::AcceptEncoding,
            "user-agent" => HttpHeaderName::UserAgent,
            "host" => HttpHeaderName::Host,
            "authorization" => HttpHeaderName::Authorization,
            "location" => HttpHeaderName::Location,
            "set-cookie" => HttpHeaderName::SetCookie,
            _ => HttpHeaderName::Custom(name_str.to_string()),
        };

        Ok(HttpHeader::new(key, value_str.to_string()))
    }
}

impl HttpResponse {
    pub fn new() -> Self {
        Self {
            version: HTTP_VERSION.to_string(),
            code: HttpStatus::Ok,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn add_header(&mut self, header: HttpHeader) {
        self.headers.push(header);
    }

    pub fn remove_header(&mut self, header: HttpHeader) {
        if let Some(idx) = self.headers.iter().position(|h| h.key == header.key) {
            self.headers.swap_remove(idx);
        }
    }

    pub fn clear_headers(&mut self) {
        self.headers.clear();
    }

    pub fn clear_body(&mut self) {
        self.body.clear();
    }

    pub fn set_code(&mut self, code: HttpStatus) {
        self.code = code;
    }

    pub fn set_body(&mut self, body: Vec<u8>) {
        self.body = body.to_vec();
    }

    pub fn get_body(&self) -> &Vec<u8> {
        &self.body
    }
}

impl fmt::Display for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "HTTP/{} {} {}{}",
            self.version,
            self.code.code(),
            self.code.reason(),
            HTTP_DELIMITER
        )?;

        for header in &self.headers {
            write!(f, "{}", header)?;
        }

        write!(f, "{}", HTTP_DELIMITER)?;

        Ok(())
    }
}
