//! # BJD Application
//!
//! 应用层，负责业务流程编排，协调领域对象和基础设施。

// DTO 模块
pub mod dtos {
    pub mod user_dto;
}

// 应用服务模块
pub mod services {
    pub mod user_service;
}

pub use services::user_service::UserService;
