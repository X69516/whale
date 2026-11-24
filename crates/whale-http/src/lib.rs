#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod error;
pub mod limits;
pub mod parser;
pub mod request;
pub mod response;

pub use error::HttpError;
pub use limits::HttpLimits;
pub use parser::{parse_request, read_request, write_response};
pub use request::{Header, HttpRequest, HttpVersion, Method};
pub use response::{HttpResponse, StatusCode};

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::io::duplex;

    use super::*;

    #[test]
    fn parses_valid_get_request() {
        let raw =
            b"GET /health?verbose=1 HTTP/1.1\r\nHost: localhost\r\nUser-Agent: whale-test\r\n\r\n";
        let request = parse_request(raw, &HttpLimits::default()).unwrap();

        assert_eq!(request.method, Method::Get);
        assert_eq!(request.target, "/health?verbose=1");
        assert_eq!(request.path(), "/health");
        assert_eq!(request.version, HttpVersion::Http11);
        assert_eq!(request.header("host"), Some("localhost"));
        assert!(request.body.is_empty());
    }

    #[test]
    fn parses_post_request_with_body() {
        let raw = b"POST /submit HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello";
        let request = parse_request(raw, &HttpLimits::default()).unwrap();

        assert_eq!(request.method, Method::Post);
        assert_eq!(request.body, b"hello");
    }

    #[test]
    fn rejects_oversized_request_line() {
        let limits = HttpLimits {
            max_request_line_bytes: 16,
            ..HttpLimits::default()
        };
        let raw = b"GET /very/long/request/target HTTP/1.1\r\nHost: localhost\r\n\r\n";

        let err = parse_request(raw, &limits).unwrap_err();
        assert!(matches!(err, HttpError::RequestLineTooLong { .. }));
        assert_eq!(err.status_code(), StatusCode::URI_TOO_LONG);
    }

    #[test]
    fn rejects_oversized_headers() {
        let limits = HttpLimits {
            max_header_bytes: 20,
            ..HttpLimits::default()
        };
        let raw = b"GET / HTTP/1.1\r\nHost: localhost\r\nX-Extra: too-much-data\r\n\r\n";

        let err = parse_request(raw, &limits).unwrap_err();
        assert!(matches!(err, HttpError::HeaderTooLarge { .. }));
        assert_eq!(
            err.status_code(),
            StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE
        );
    }

    #[test]
    fn rejects_too_many_headers() {
        let limits = HttpLimits {
            max_header_count: 1,
            ..HttpLimits::default()
        };
        let raw = b"GET / HTTP/1.1\r\nHost: localhost\r\nX-One: 1\r\n\r\n";

        let err = parse_request(raw, &limits).unwrap_err();
        assert!(matches!(err, HttpError::TooManyHeaders { .. }));
    }

    #[test]
    fn rejects_oversized_body() {
        let limits = HttpLimits {
            max_body_bytes: 4,
            ..HttpLimits::default()
        };
        let raw = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello";

        let err = parse_request(raw, &limits).unwrap_err();
        assert!(matches!(
            err,
            HttpError::BodyTooLarge {
                actual: 5,
                limit: 4
            }
        ));
        assert_eq!(err.status_code(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[test]
    fn rejects_duplicate_content_length() {
        let raw = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello";

        assert!(matches!(
            parse_request(raw, &HttpLimits::default()),
            Err(HttpError::AmbiguousFraming)
        ));
    }

    #[test]
    fn rejects_content_length_and_transfer_encoding() {
        let raw = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\nhello";

        assert!(matches!(
            parse_request(raw, &HttpLimits::default()),
            Err(HttpError::AmbiguousFraming)
        ));
    }

    #[test]
    fn rejects_missing_host_in_http11() {
        let raw = b"GET / HTTP/1.1\r\nUser-Agent: test\r\n\r\n";

        assert!(matches!(
            parse_request(raw, &HttpLimits::default()),
            Err(HttpError::MalformedRequest(_))
        ));
    }

    #[test]
    fn rejects_obsolete_header_folding() {
        let raw = b"GET / HTTP/1.1\r\nHost: localhost\r\n folded\r\n\r\n";

        assert!(matches!(
            parse_request(raw, &HttpLimits::default()),
            Err(HttpError::MalformedRequest(_))
        ));
    }

    #[test]
    fn serializes_response_with_default_headers() {
        let response = HttpResponse::text(StatusCode::OK, b"ok");
        let wire = String::from_utf8(response.to_bytes()).unwrap();

        assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(wire.contains("Content-Type: text/plain; charset=utf-8\r\n"));
        assert!(wire.contains("Content-Length: 2\r\n"));
        assert!(wire.contains("Connection: close\r\n"));
        assert!(wire.ends_with("\r\n\r\nok"));
    }

    #[tokio::test]
    async fn reads_and_writes_http_over_async_stream() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let (mut client, mut server) = duplex(4096);
        client
            .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await
            .unwrap();

        let request = read_request(&mut server, &HttpLimits::default())
            .await
            .unwrap();
        assert_eq!(request.method, Method::Get);
        assert_eq!(request.path(), "/health");

        let response = HttpResponse::text(StatusCode::OK, b"healthy");
        write_response(&mut server, &response).await.unwrap();
        drop(server);

        let mut buf = Vec::new();
        client.read_to_end(&mut buf).await.unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert!(text.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(text.ends_with("\r\n\r\nhealthy"));
    }

    #[tokio::test]
    async fn times_out_incomplete_request() {
        let (mut _client, mut server) = duplex(1024);
        let limits = HttpLimits {
            request_timeout: Duration::from_millis(30),
            ..HttpLimits::default()
        };

        let err = read_request(&mut server, &limits).await.unwrap_err();
        assert!(matches!(err, HttpError::Timeout));
    }
}
