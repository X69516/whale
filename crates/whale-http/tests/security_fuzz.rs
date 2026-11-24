use std::time::Duration;

use tokio::io::{AsyncWriteExt, duplex};
use whale_http::{
    Header, HttpError, HttpLimits, HttpResponse, StatusCode, parse_request, read_request,
};

/// Simple deterministic xorshift64 PRNG so fuzz-corpus tests are repeatable in CI.
struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill_bytes(&mut self, len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next() & 0xff) as u8);
        }
        out
    }
}

#[test]
fn fuzz_parse_request_arbitrary_inputs_never_panics() {
    let limits = HttpLimits {
        max_request_line_bytes: 128,
        max_header_bytes: 512,
        max_header_count: 16,
        max_body_bytes: 256,
        request_timeout: Duration::from_secs(1),
    };

    let mut rng = XorShift64(0x9e37_79b9_7f4a_7c15);

    for i in 0..1500 {
        let len = (rng.next() as usize) % 1024;
        let bytes = rng.fill_bytes(len);
        let _ = parse_request(&bytes, &limits);

        // Also mutate a valid baseline request to hit edge parser branches.
        let mut mutated =
            b"POST /api/v1/items?a=1 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 4\r\n\r\ntest"
                .to_vec();
        if !mutated.is_empty() {
            let idx = (rng.next() as usize) % mutated.len();
            mutated[idx] = ((rng.next() + i) & 0xff) as u8;
            let _ = parse_request(&mutated, &limits);
        }
    }
}

#[test]
fn rejects_http_request_smuggling_and_crlf_injection_vectors() {
    let limits = HttpLimits::default();

    // Whitespace before colon in header name (RFC 9112 §5.1).
    let space_before_colon = b"GET / HTTP/1.1\r\nHost: localhost\r\nContent-Length : 0\r\n\r\n";
    assert!(matches!(
        parse_request(space_before_colon, &limits),
        Err(HttpError::InvalidHeaderName)
    ));

    // Negative or non-numeric Content-Length.
    let signed_cl = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: +5\r\n\r\nhello";
    assert!(matches!(
        parse_request(signed_cl, &limits),
        Err(HttpError::InvalidContentLength)
    ));

    // HTTP/2 cleartext preface rejected.
    let h2_preface = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
    assert!(parse_request(h2_preface, &limits).is_err());

    // Duplicate Host header rejected in HTTP/1.1.
    let dup_host = b"GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n";
    assert!(matches!(
        parse_request(dup_host, &limits),
        Err(HttpError::MalformedRequest(_))
    ));

    // CRLF injection rejected on header construction and response builder.
    assert!(matches!(
        Header::new("X-Test", "ok\r\nInjected: evil"),
        Err(HttpError::InvalidHeaderValue)
    ));
    assert!(matches!(
        HttpResponse::new(StatusCode::OK).with_header("X-Bad\nName", "val"),
        Err(HttpError::InvalidHeaderName)
    ));
}

#[tokio::test]
async fn slowloris_partial_headers_trigger_timeout_or_limit() {
    let (mut client, mut server) = duplex(1024);
    let limits = HttpLimits {
        request_timeout: Duration::from_millis(30),
        ..HttpLimits::default()
    };

    client
        .write_all(b"GET / HTTP/1.1\r\nHost: local")
        .await
        .unwrap();
    let err = read_request(&mut server, &limits).await.unwrap_err();
    assert!(matches!(err, HttpError::Timeout));
}
