#[derive(Debug)]
pub struct Response {
    status_code: usize,
    body: Option<String>,
}

impl Response {
    //  HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, Rust!\n
    pub fn to_http_response(self: &Response) -> String {
        todo!("Todo")
    }
}
