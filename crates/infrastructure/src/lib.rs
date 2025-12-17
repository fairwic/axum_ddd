//! # BJD Infrastructure
//!
//! 基础设施层，实现领域层定义的接口。

// 配置管理模块
pub mod config;

// 数据库模型
pub mod models {
    pub mod user_model;
}

// Postgres 持久化模块
pub mod postgres {
    pub mod user_repo;
}

// Redis 模块
pub mod redis {
    pub mod cache;
}

pub use config::AppConfig;
pub use postgres::user_repo::PgUserRepository;
pub use redis::cache::RedisCacheService;
