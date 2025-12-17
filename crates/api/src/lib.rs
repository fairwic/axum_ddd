//! # BJD API
//!
//! HTTP API 层，处理请求和响应。

// handlers 模块
pub mod handlers {
    pub mod health_handler;
    pub mod user_handler;
}

// middleware 模块
pub mod middleware {
    pub mod auth;
}

// request 模块
pub mod request {
    pub mod user_req;
}

pub mod router;

pub use router::{create_router, AppState};
