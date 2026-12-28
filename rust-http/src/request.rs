use std::error::Error;

pub struct Request {
    method: String,
    route: String,
}

impl Request {
    pub fn parse(lines: &[String]) -> Result<Self, Box<dyn Error>> {
        let request_line = match lines.get(0) {
            Some(request_line) => request_line,
            None => return Err("Couldnt Parse the Request".into()),
        };

        let mut parts = request_line.split_whitespace();
        let method = parts.next().ok_or("Couldnt parse the Method")?.to_string();
        let route = parts.next().ok_or("Couldnt parse the route")?.to_string();

        Ok(Self { method, route })
    }

    pub fn method(&self) -> &str {
        &self.method
    }

    pub fn route(&self) -> &str {
        &self.route
    }
}
