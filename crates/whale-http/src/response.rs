use std::fmt;

use crate::request::{Header, HttpVersion};

/// HTTP response status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StatusCode(u16);

impl StatusCode {
    pub const OK: Self = Self(200);
    pub const BAD_REQUEST: Self = Self(400);
    pub const UNAUTHORIZED: Self = Self(401);
    pub const FORBIDDEN: Self = Self(403);
    pub const NOT_FOUND: Self = Self(404);
    pub const METHOD_NOT_ALLOWED: Self = Self(405);
    pub const REQUEST_TIMEOUT: Self = Self(408);
    pub const PAYLOAD_TOO_LARGE: Self = Self(413);
    pub const URI_TOO_LONG: Self = Self(414);
    pub const REQUEST_HEADER_FIELDS_TOO_LARGE: Self = Self(431);
    pub const INTERNAL_SERVER_ERROR: Self = Self(500);
    pub const NOT_IMPLEMENTED: Self = Self(501);
    pub const SERVICE_UNAVAILABLE: Self = Self(503);
    pub const HTTP_VERSION_NOT_SUPPORTED: Self = Self(505);

    /// Returns the numeric status code.
    pub const fn as_u16(self) -> u16 {
        self.0
    }

    /// Returns the canonical reason phrase for known status codes.
    pub const fn reason_phrase(self) -> &'static str {
        match self.0 {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            408 => "Request Timeout",
            413 => "Payload Too Large",
            414 => "URI Too Long",
            431 => "Request Header Fields Too Large",
            500 => "Internal Server Error",
            501 => "Not Implemented",
            503 => "Service Unavailable",
            505 => "HTTP Version Not Supported",
            _ => "Unknown",
        }
    }
}

impl fmt::Display for StatusCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.0, self.reason_phrase())
    }
}

/// Serializable HTTP/1.1 response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub version: HttpVersion,
    pub status: StatusCode,
    pub headers: Vec<Header>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Creates an empty response with the given status code.
    pub fn new(status: StatusCode) -> Self {
        Self {
            version: HttpVersion::Http11,
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    /// Creates a `text/plain; charset=utf-8` response with the given body.
    pub fn text(status: StatusCode, body: impl Into<Vec<u8>>) -> Self {
        let mut response = Self::new(status);
        response.headers.push(Header {
            name: "Content-Type".to_string(),
            value: "text/plain; charset=utf-8".to_string(),
        });
        response.body = body.into();
        response
    }

    /// Appends a validated header to the response.
    pub fn with_header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, crate::error::HttpError> {
        self.headers.push(Header::new(name, value)?);
        Ok(self)
    }

    /// Serializes the response to HTTP/1.1 wire bytes, ensuring `Content-Length`
    /// and `Connection: close` are present.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(128 + self.body.len());

        let status_line = format!(
            "{} {} {}\r\n",
            self.version.as_str(),
            self.status.as_u16(),
            self.status.reason_phrase()
        );
        out.extend_from_slice(status_line.as_bytes());

        let mut has_content_length = false;
        let mut has_connection = false;

        for header in &self.headers {
            if header.name.eq_ignore_ascii_case("content-length") {
                has_content_length = true;
            }
            if header.name.eq_ignore_ascii_case("connection") {
                has_connection = true;
            }
            out.extend_from_slice(header.name.as_bytes());
            out.extend_from_slice(b": ");
            out.extend_from_slice(header.value.as_bytes());
            out.extend_from_slice(b"\r\n");
        }

        if !has_content_length {
            let line = format!("Content-Length: {}\r\n", self.body.len());
            out.extend_from_slice(line.as_bytes());
        }

        if !has_connection {
            out.extend_from_slice(b"Connection: close\r\n");
        }

        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&self.body);
        out
    }
}
