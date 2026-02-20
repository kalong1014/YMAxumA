pub mod auth_middleware;
pub mod cache;
pub mod context;
pub mod cross_platform;
pub mod database;
pub mod deps;
pub mod error_recovery;
pub mod iterate_api;
pub mod middleware;
pub mod plugin_route_manager;
pub mod route;
pub mod route_generator;
pub mod state;

// HTTP3支持（通过功能标志控制）
#[cfg(feature = "http3")]
pub mod http_3;
