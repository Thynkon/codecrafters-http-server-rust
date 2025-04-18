use std::fmt;

use crate::http_status::HttpStatus;

const HTTP_VERSION: &str = "1.1";
const HTTP_DELIMITER: &str = "\r\n";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HttpHeaderName {
    ContentType,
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
            HttpHeaderName::ContentLength => "Content-Length",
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
}

impl fmt::Display for HttpHeader {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}{}", self.key, self.value, HTTP_DELIMITER)
    }
}

pub struct HttpResponse<'a> {
    version: &'a str,
    code: HttpStatus,
    headers: Vec<HttpHeader>,
    body: Vec<u8>,
}

impl<'a> HttpResponse<'a> {
    pub fn new() -> Self {
        Self {
            version: HTTP_VERSION,
            code: HttpStatus::Ok,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn add_header(&mut self, header: HttpHeader) {
        self.headers.push(header);
    }

    pub fn set_code(&mut self, code: HttpStatus) {
        self.code = code;
    }

    pub fn set_body(&mut self, body: &[u8]) {
        self.body = body.to_vec();
    }
}

impl fmt::Display for HttpResponse<'_> {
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
