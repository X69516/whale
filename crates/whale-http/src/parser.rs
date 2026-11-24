use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::timeout,
};

use crate::{
    error::HttpError,
    limits::HttpLimits,
    request::{Header, HttpRequest, HttpVersion, Method},
    response::HttpResponse,
};

/// Parses a complete HTTP/1.x request from `raw` while enforcing `limits`.
pub fn parse_request(raw: &[u8], limits: &HttpLimits) -> Result<HttpRequest, HttpError> {
    limits.validate()?;

    let (head_end, body_start) = find_header_terminator(raw).ok_or_else(|| {
        if raw.len() > limits.max_request_line_bytes + limits.max_header_bytes {
            HttpError::HeaderTooLarge {
                limit: limits.max_header_bytes,
            }
        } else {
            HttpError::MalformedRequest("missing header terminator")
        }
    })?;

    let head = &raw[..head_end];
    let body_slice = &raw[body_start..];

    let (request_line_bytes, header_block) = split_request_line(head, limits)?;
    let (method, target, version) = parse_request_line(request_line_bytes)?;
    let headers = parse_headers(header_block, limits)?;

    if version == HttpVersion::Http11 && !has_single_valid_host(&headers) {
        return Err(HttpError::MalformedRequest(
            "HTTP/1.1 request must contain a single non-empty Host header",
        ));
    }

    let content_length = resolve_body_length(&headers, limits)?;

    if body_slice.len() < content_length {
        return Err(HttpError::MalformedRequest("truncated request body"));
    }

    if body_slice.len() > content_length {
        return Err(HttpError::MalformedRequest(
            "unexpected trailing bytes after request body",
        ));
    }

    Ok(HttpRequest {
        method,
        target,
        version,
        headers,
        body: body_slice.to_vec(),
    })
}

/// Reads and parses a single HTTP/1.x request from an async stream within `limits`.
pub async fn read_request<S>(stream: &mut S, limits: &HttpLimits) -> Result<HttpRequest, HttpError>
where
    S: AsyncRead + Unpin,
{
    limits.validate()?;

    timeout(limits.request_timeout, read_request_inner(stream, limits))
        .await
        .map_err(|_| HttpError::Timeout)?
}

/// Writes an [`HttpResponse`] to an async stream and flushes it.
pub async fn write_response<S>(stream: &mut S, response: &HttpResponse) -> Result<(), HttpError>
where
    S: AsyncWrite + Unpin,
{
    let bytes = response.to_bytes();
    stream.write_all(&bytes).await?;
    stream.flush().await?;
    Ok(())
}

async fn read_request_inner<S>(
    stream: &mut S,
    limits: &HttpLimits,
) -> Result<HttpRequest, HttpError>
where
    S: AsyncRead + Unpin,
{
    let max_head_bytes = limits
        .max_request_line_bytes
        .saturating_add(limits.max_header_bytes)
        .saturating_add(4);

    let mut buffer = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];

    let (head_end, body_start) = loop {
        if let Some(pos) = find_header_terminator(&buffer) {
            break pos;
        }

        if buffer.len() > max_head_bytes {
            return Err(HttpError::HeaderTooLarge {
                limit: limits.max_header_bytes,
            });
        }

        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            if buffer.is_empty() {
                return Err(HttpError::ConnectionClosed);
            }
            return Err(HttpError::MalformedRequest(
                "connection closed before headers completed",
            ));
        }

        buffer.extend_from_slice(&chunk[..read]);
    };

    let head = &buffer[..head_end];
    let (request_line_bytes, header_block) = split_request_line(head, limits)?;
    let (method, target, version) = parse_request_line(request_line_bytes)?;
    let headers = parse_headers(header_block, limits)?;

    if version == HttpVersion::Http11 && !has_single_valid_host(&headers) {
        return Err(HttpError::MalformedRequest(
            "HTTP/1.1 request must contain a single non-empty Host header",
        ));
    }

    let content_length = resolve_body_length(&headers, limits)?;

    let total_required = body_start + content_length;
    while buffer.len() < total_required {
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            return Err(HttpError::MalformedRequest(
                "connection closed before request body completed",
            ));
        }
        buffer.extend_from_slice(&chunk[..read]);
    }

    let body = buffer[body_start..total_required].to_vec();

    Ok(HttpRequest {
        method,
        target,
        version,
        headers,
        body,
    })
}

fn find_header_terminator(buf: &[u8]) -> Option<(usize, usize)> {
    buf.windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|pos| (pos, pos + 4))
}

fn split_request_line<'a>(
    head: &'a [u8],
    limits: &HttpLimits,
) -> Result<(&'a [u8], &'a [u8]), HttpError> {
    let line_end = head
        .windows(2)
        .position(|window| window == b"\r\n")
        .unwrap_or(head.len());

    let request_line = &head[..line_end];
    if request_line.len() > limits.max_request_line_bytes {
        return Err(HttpError::RequestLineTooLong {
            limit: limits.max_request_line_bytes,
        });
    }

    let header_block = if line_end < head.len() {
        &head[line_end + 2..]
    } else {
        &[]
    };

    if header_block.len() > limits.max_header_bytes {
        return Err(HttpError::HeaderTooLarge {
            limit: limits.max_header_bytes,
        });
    }

    Ok((request_line, header_block))
}

fn parse_request_line(line: &[u8]) -> Result<(Method, String, HttpVersion), HttpError> {
    let line_str = std::str::from_utf8(line)
        .map_err(|_| HttpError::MalformedRequest("non-UTF-8 request line"))?;

    let mut parts = line_str.split(' ');
    let method_str = parts
        .next()
        .ok_or(HttpError::MalformedRequest("missing method"))?;
    let target_str = parts
        .next()
        .ok_or(HttpError::MalformedRequest("missing request target"))?;
    let version_str = parts
        .next()
        .ok_or(HttpError::MalformedRequest("missing HTTP version"))?;

    if parts.next().is_some() {
        return Err(HttpError::MalformedRequest(
            "unexpected extra component in request line",
        ));
    }

    let method = Method::parse(method_str)?;

    if !is_valid_target(target_str) {
        return Err(HttpError::InvalidTarget);
    }

    let version = HttpVersion::parse(version_str)?;

    Ok((method, target_str.to_string(), version))
}

fn is_valid_target(target: &str) -> bool {
    !target.is_empty()
        && (target.starts_with('/') || target == "*")
        && target.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

fn parse_headers(block: &[u8], limits: &HttpLimits) -> Result<Vec<Header>, HttpError> {
    if block.is_empty() {
        return Ok(Vec::new());
    }

    let block_str =
        std::str::from_utf8(block).map_err(|_| HttpError::MalformedRequest("non-UTF-8 headers"))?;

    let mut headers = Vec::new();
    for line in block_str.split("\r\n") {
        if line.is_empty() {
            return Err(HttpError::MalformedRequest(
                "empty line inside header block",
            ));
        }

        // Reject obsolete line folding (obs-fold) to prevent smuggling.
        if line.starts_with(' ') || line.starts_with('\t') {
            return Err(HttpError::MalformedRequest(
                "obsolete header folding is not permitted",
            ));
        }

        if headers.len() >= limits.max_header_count {
            return Err(HttpError::TooManyHeaders {
                limit: limits.max_header_count,
            });
        }

        let (name, raw_value) = line.split_once(':').ok_or(HttpError::MalformedRequest(
            "header missing colon separator",
        ))?;

        // Reject whitespace before the colon (RFC 9112 §5.1).
        if name.ends_with(' ') || name.ends_with('\t') {
            return Err(HttpError::InvalidHeaderName);
        }

        let value = raw_value.trim_matches(|c| c == ' ' || c == '\t');
        headers.push(Header::new(name, value)?);
    }

    Ok(headers)
}

fn has_single_valid_host(headers: &[Header]) -> bool {
    let mut hosts = headers
        .iter()
        .filter(|h| h.name.eq_ignore_ascii_case("host"));

    match (hosts.next(), hosts.next()) {
        (Some(host), None) => !host.value.trim().is_empty(),
        _ => false,
    }
}

fn resolve_body_length(headers: &[Header], limits: &HttpLimits) -> Result<usize, HttpError> {
    let has_transfer_encoding = headers
        .iter()
        .any(|h| h.name.eq_ignore_ascii_case("transfer-encoding"));

    let mut content_lengths = headers
        .iter()
        .filter(|h| h.name.eq_ignore_ascii_case("content-length"));

    let first_cl = content_lengths.next();
    if content_lengths.next().is_some() {
        // Reject duplicate Content-Length headers outright to prevent request smuggling.
        return Err(HttpError::AmbiguousFraming);
    }

    if has_transfer_encoding && first_cl.is_some() {
        return Err(HttpError::AmbiguousFraming);
    }

    if has_transfer_encoding {
        return Err(HttpError::UnsupportedTransferEncoding);
    }

    match first_cl {
        None => Ok(0),
        Some(header) => {
            if header.value.is_empty() || !header.value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(HttpError::InvalidContentLength);
            }

            let len = header
                .value
                .parse::<usize>()
                .map_err(|_| HttpError::InvalidContentLength)?;

            if len > limits.max_body_bytes {
                return Err(HttpError::BodyTooLarge {
                    actual: len,
                    limit: limits.max_body_bytes,
                });
            }

            Ok(len)
        }
    }
}
