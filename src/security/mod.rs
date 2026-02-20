//! 安全模块
//!
//! 提供加密、安全评估、安全加固、安全监控、安全扫描、安全审计、零信任架构、API密钥管理等功能

pub mod api_key;
pub mod assessment;
pub mod audit;
pub mod encrypt;
pub mod encrypt_service;
pub mod hardening;
pub mod monitor;
pub mod plugin_signature;
pub mod scanner;
pub mod script;
pub mod zero_trust;

pub use api_key::{ApiKey, ApiKeyConfig, ApiKeyManager, ApiKeyStatus};
pub use assessment::{AssessmentConfig, AssessmentResult, SecurityAssessment};
pub use audit::{SecurityAuditConfig, SecurityAuditReport, SecurityAuditResult, SecurityAuditTool};
pub use encrypt::{EncryptConfig, EncryptError, EncryptionService};
pub use encrypt_service::{EncryptService, EncryptServiceManager};
pub use hardening::{HardeningConfig, HardeningItem, SecurityHardening};
pub use monitor::{MonitorConfig, SecurityAlert, SecurityEvent, SecurityMonitor};
pub use plugin_signature::{PluginSignature, PluginSignatureVerifier};
pub use scanner::{
    ScanScope, ScanType, SecurityScanConfig, SecurityScanner, SecurityVulnerability,
    VulnerabilitySeverity,
};
pub use script::{
    ScriptSandbox, ScriptSecurityConfig, ScriptSecurityManager, ScriptSecurityViolation,
    ScriptViolationSeverity, ScriptViolationType,
};
pub use zero_trust::{ZeroTrustConfig, ZeroTrustManager, ZeroTrustState};
