use crate::server::status_code::StatusCode;

#[derive(Debug)]
pub struct Response {
    status_code: StatusCode,
    body: Option<String>,
}

impl Response {
    pub fn new(status_code: StatusCode) -> Self {
        Self {
            status_code,
            body: None,
        }
    }

    pub fn with_body(mut self: Response, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    //  HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, Rust!\n
    pub fn to_string(self: &Response) -> String {
        let code = self.status_code.code();
        let reason = self.status_code.reason();
        let body = match &self.body {
            Some(content) => content.as_str(),
            None => "",
        };

        format!(
            "HTTP/1.1 {} {}\r\nContent-Length: {}\r\n\r\n{}",
            code,
            reason,
            body.len(),
            body
        )
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let string_res = self.to_string();
        string_res.into_bytes()
    }
}
