#[derive(Debug)]
pub struct StatusCode {
    code: u16,
    reason: &'static str,
}

impl StatusCode {
    pub fn code(&self) -> u16 {
        self.code
    }

    pub fn reason(&self) -> &'static str {
        self.reason
    }
}

impl StatusCode {
    pub const OK: Self = Self {
        code: 200,
        reason: "OK",
    };

    pub const INTERNAL_SERVER_ERROR: Self = Self {
        code: 500,
        reason: "Internal Server Error",
    };

    pub const NOT_FOUND: Self = Self {
        code: 404,
        reason: "Not Found",
    };
}
