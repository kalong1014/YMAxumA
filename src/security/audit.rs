//! 自动化安全审计工具模块
//! 用于定期扫描系统安全漏洞，生成审计报告，跟踪漏洞修复情况

use serde::{Deserialize, Serialize};
use std::time::Instant;

/// 安全审计配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditConfig {
    /// 是否启用自动审计
    pub enabled: bool,
    /// 扫描间隔(小时)
    pub scan_interval: u32,
    /// 扫描类型
    pub scan_types: Vec<super::scanner::ScanType>,
    /// 扫描目标
    pub scan_targets: Vec<String>,
    /// 是否生成详细报告
    pub generate_detailed_report: bool,
    /// 是否发送告警通知
    pub send_alerts: bool,
    /// 告警阈值配置
    pub alert_thresholds: std::collections::HashMap<super::scanner::VulnerabilitySeverity, u32>,
    /// 报告保存路径
    pub report_path: String,
    /// 历史记录保存时间(天)
    pub history_days: u32,
}

/// 安全审计结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditResult {
    /// 审计ID
    pub audit_id: String,
    /// 审计时间
    pub audit_time: String,
    /// 审计目标
    pub targets: Vec<String>,
    /// 扫描类型
    pub scan_types: Vec<super::scanner::ScanType>,
    /// 发现的漏洞
    pub vulnerabilities: Vec<super::scanner::SecurityVulnerability>,
    /// 审计统计
    pub statistics: AuditStatistics,
    /// 审计状态
    pub status: String,
    /// 审计持续时间(秒)
    pub duration: u64,
    /// 报告路径
    pub report_path: Option<String>,
}

/// 审计统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStatistics {
    /// 总扫描目标数
    pub total_targets: usize,
    /// 总扫描类型数
    pub total_scan_types: usize,
    /// 总漏洞数
    pub total_vulnerabilities: usize,
    /// 按严重程度统计
    pub vulnerabilities_by_severity:
        std::collections::HashMap<super::scanner::VulnerabilitySeverity, usize>,
    /// 按类型统计
    pub vulnerabilities_by_type: std::collections::HashMap<super::scanner::ScanType, usize>,
    /// 按目标统计
    pub vulnerabilities_by_target: std::collections::HashMap<String, usize>,
    /// 新增漏洞数
    pub new_vulnerabilities: usize,
    /// 已修复漏洞数
    pub fixed_vulnerabilities: usize,
    /// 持续存在的漏洞数
    pub persistent_vulnerabilities: usize,
}

/// 漏洞跟踪信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityTracking {
    /// 漏洞ID
    pub vulnerability_id: String,
    /// 首次发现时间
    pub first_found: String,
    /// 最近发现时间
    pub last_found: String,
    /// 状态
    pub status: VulnerabilityStatus,
    /// 修复尝试次数
    pub fix_attempts: u32,
    /// 修复时间
    pub fixed_at: Option<String>,
    /// 修复方法
    pub fix_method: Option<String>,
    /// 验证状态
    pub verification_status: Option<VerificationStatus>,
    /// 验证时间
    pub verified_at: Option<String>,
}

/// 漏洞状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VulnerabilityStatus {
    New,
    InProgress,
    Fixed,
    FalsePositive,
    Accepted,
}

/// 验证状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VerificationStatus {
    Pending,
    Verified,
    Failed,
}

/// 安全审计报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditReport {
    /// 报告ID
    pub report_id: String,
    /// 报告标题
    pub title: String,
    /// 报告时间
    pub report_time: String,
    /// 审计结果
    pub audit_result: SecurityAuditResult,
    /// 摘要
    pub summary: String,
    /// 详细发现
    pub findings: Vec<DetailedFinding>,
    /// 建议
    pub recommendations: Vec<String>,
    /// 风险评估
    pub risk_assessment: RiskAssessment,
    /// 历史对比
    pub historical_comparison: Option<HistoricalComparison>,
}

/// 详细发现
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedFinding {
    /// 发现ID
    pub finding_id: String,
    /// 漏洞
    pub vulnerability: super::scanner::SecurityVulnerability,
    /// 详细描述
    pub detailed_description: String,
    /// 影响分析
    pub impact_analysis: String,
    /// 修复建议
    pub remediation_suggestions: Vec<String>,
    /// 优先级
    pub priority: String,
}

/// 风险评估
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    /// 整体风险级别
    pub overall_risk: String,
    /// 风险评分
    pub risk_score: f64,
    /// 关键风险点
    pub critical_risks: Vec<String>,
    /// 风险趋势
    pub risk_trend: String,
    /// 合规状态
    pub compliance_status: String,
}

/// 历史对比
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalComparison {
    /// 上次审计ID
    pub previous_audit_id: String,
    /// 漏洞变化
    pub vulnerability_changes: VulnerabilityChanges,
    /// 风险变化
    pub risk_change: f64,
    /// 修复率
    pub fix_rate: f64,
    /// 新增漏洞
    pub new_vulnerabilities: Vec<super::scanner::SecurityVulnerability>,
    /// 已修复漏洞
    pub fixed_vulnerabilities: Vec<super::scanner::SecurityVulnerability>,
}

/// 漏洞变化
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityChanges {
    /// 总数变化
    pub total_change: i32,
    /// 按严重程度变化
    pub changes_by_severity: std::collections::HashMap<super::scanner::VulnerabilitySeverity, i32>,
    /// 按类型变化
    pub changes_by_type: std::collections::HashMap<super::scanner::ScanType, i32>,
}

/// 安全审计工具
#[derive(Clone)]
pub struct SecurityAuditTool {
    /// 配置
    config: SecurityAuditConfig,
    /// 扫描器
    scanner: super::scanner::SecurityScanner,
    /// 漏洞跟踪
    vulnerability_tracking: std::sync::Arc<
        tokio::sync::RwLock<std::collections::HashMap<String, VulnerabilityTracking>>,
    >,
    /// 审计历史
    audit_history: std::sync::Arc<tokio::sync::RwLock<Vec<SecurityAuditResult>>>,
}

impl SecurityAuditTool {
    /// 创建新的安全审计工具
    pub fn new(config: SecurityAuditConfig) -> Self {
        let scanner_config = super::scanner::SecurityScanConfig {
            scan_types: config.scan_types.clone(),
            scan_scope: super::scanner::ScanScope::Full,
            enable_deep_scan: true,
            scan_timeout: 600,
        };

        let scanner = super::scanner::SecurityScanner::new(scanner_config);

        Self {
            config,
            scanner,
            vulnerability_tracking: std::sync::Arc::new(tokio::sync::RwLock::new(
                std::collections::HashMap::new(),
            )),
            audit_history: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
        }
    }

    /// 初始化安全审计工具
    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error>> {
        // 确保报告路径存在
        std::fs::create_dir_all(&self.config.report_path)
            .map_err(|e| format!("创建报告路径失败: {}", e))?;

        // 清理旧的审计记录
        self.cleanup_old_audit_history().await?;

        Ok(())
    }

    /// 执行安全审计
    pub async fn perform_audit(
        &mut self,
    ) -> Result<SecurityAuditResult, Box<dyn std::error::Error>> {
        let start_time = Instant::now();
        let audit_id = format!(
            "audit-{}-{}",
            chrono::Utc::now().timestamp(),
            rand::random::<u32>()
        );

        let mut vulnerabilities = Vec::new();

        // 扫描所有目标
        for target in &self.config.scan_targets {
            let mut scanner = self.scanner.clone();
            let _stats = scanner.scan(target);
            vulnerabilities.extend(scanner.get_scan_results().to_vec());
        }

        // 去重漏洞
        let unique_vulnerabilities = self.deduplicate_vulnerabilities(vulnerabilities);

        // 更新漏洞跟踪
        let (new_count, fixed_count, persistent_count) = self
            .update_vulnerability_tracking(&unique_vulnerabilities)
            .await?;

        // 生成统计信息
        let statistics = self
            .generate_statistics(
                &unique_vulnerabilities,
                new_count,
                fixed_count,
                persistent_count,
            )
            .await;

        // 生成审计结果
        let audit_result = SecurityAuditResult {
            audit_id: audit_id.clone(),
            audit_time: chrono::Utc::now().to_string(),
            targets: self.config.scan_targets.clone(),
            scan_types: self.config.scan_types.clone(),
            vulnerabilities: unique_vulnerabilities,
            statistics,
            status: "completed".to_string(),
            duration: start_time.elapsed().as_secs(),
            report_path: None,
        };

        // 生成报告
        let report_path = if self.config.generate_detailed_report {
            Some(self.generate_report(&audit_result).await?)
        } else {
            None
        };

        // 更新报告路径
        let mut audit_result_with_report = audit_result;
        audit_result_with_report.report_path = report_path;

        // 保存审计结果
        self.save_audit_result(&audit_result_with_report).await?;

        // 检查是否需要发送告警
        if self.config.send_alerts {
            self.check_and_send_alerts(&audit_result_with_report)
                .await?;
        }

        Ok(audit_result_with_report)
    }

    /// 去重漏洞
    fn deduplicate_vulnerabilities(
        &self,
        vulnerabilities: Vec<super::scanner::SecurityVulnerability>,
    ) -> Vec<super::scanner::SecurityVulnerability> {
        let mut unique_vulnerabilities = Vec::new();
        let mut seen_ids = std::collections::HashSet::new();

        for vuln in vulnerabilities {
            if !seen_ids.contains(&vuln.id) {
                seen_ids.insert(vuln.id.clone());
                unique_vulnerabilities.push(vuln);
            }
        }

        unique_vulnerabilities
    }

    /// 更新漏洞跟踪
    async fn update_vulnerability_tracking(
        &self,
        vulnerabilities: &Vec<super::scanner::SecurityVulnerability>,
    ) -> Result<(usize, usize, usize), Box<dyn std::error::Error>> {
        let mut tracking = self.vulnerability_tracking.write().await;

        let mut new_count = 0;
        let mut fixed_count = 0;
        let mut persistent_count = 0;

        // 标记所有现有漏洞为可能已修复
        for (_, vuln_tracking) in tracking.iter_mut() {
            vuln_tracking.status = VulnerabilityStatus::Fixed;
        }

        // 更新或添加新漏洞
        for vuln in vulnerabilities {
            if let Some(tracking_info) = tracking.get_mut(&vuln.id) {
                // 漏洞仍然存在
                tracking_info.last_found = chrono::Utc::now().to_string();
                tracking_info.status = VulnerabilityStatus::InProgress;
                persistent_count += 1;
            } else {
                // 新漏洞
                let new_tracking = VulnerabilityTracking {
                    vulnerability_id: vuln.id.clone(),
                    first_found: chrono::Utc::now().to_string(),
                    last_found: chrono::Utc::now().to_string(),
                    status: VulnerabilityStatus::New,
                    fix_attempts: 0,
                    fixed_at: None,
                    fix_method: None,
                    verification_status: None,
                    verified_at: None,
                };
                tracking.insert(vuln.id.clone(), new_tracking);
                new_count += 1;
            }
        }

        // 统计已修复的漏洞
        for (_, vuln_tracking) in tracking.iter() {
            if vuln_tracking.status == VulnerabilityStatus::Fixed {
                fixed_count += 1;
            }
        }

        Ok((new_count, fixed_count, persistent_count))
    }

    /// 生成统计信息
    async fn generate_statistics(
        &self,
        vulnerabilities: &Vec<super::scanner::SecurityVulnerability>,
        new_count: usize,
        fixed_count: usize,
        persistent_count: usize,
    ) -> AuditStatistics {
        let mut by_severity = std::collections::HashMap::new();
        let mut by_type = std::collections::HashMap::new();
        let mut by_target = std::collections::HashMap::new();

        // 按严重程度统计
        for vuln in vulnerabilities {
            *by_severity.entry(vuln.severity.clone()).or_insert(0) += 1;
        }

        // 按类型统计
        for vuln in vulnerabilities {
            *by_type.entry(vuln.vulnerability_type.clone()).or_insert(0) += 1;
        }

        // 按目标统计
        for vuln in vulnerabilities {
            for component in &vuln.affected_components {
                *by_target.entry(component.clone()).or_insert(0) += 1;
            }
        }

        AuditStatistics {
            total_targets: self.config.scan_targets.len(),
            total_scan_types: self.config.scan_types.len(),
            total_vulnerabilities: vulnerabilities.len(),
            vulnerabilities_by_severity: by_severity,
            vulnerabilities_by_type: by_type,
            vulnerabilities_by_target: by_target,
            new_vulnerabilities: new_count,
            fixed_vulnerabilities: fixed_count,
            persistent_vulnerabilities: persistent_count,
        }
    }

    /// 生成报告
    async fn generate_report(
        &self,
        audit_result: &SecurityAuditResult,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let report_id = format!("report-{}", audit_result.audit_id);
        let report_filename = format!("{}/{}.json", self.config.report_path, report_id);

        // 生成详细发现
        let findings = self.generate_findings(&audit_result.vulnerabilities).await;

        // 生成建议
        let recommendations = self
            .generate_recommendations(&audit_result.vulnerabilities)
            .await;

        // 生成风险评估
        let risk_assessment = self
            .generate_risk_assessment(&audit_result.vulnerabilities)
            .await;

        // 生成历史对比
        let historical_comparison = self.generate_historical_comparison(audit_result).await.ok();

        // 生成报告
        let report = SecurityAuditReport {
            report_id,
            title: format!("安全审计报告 - {}", audit_result.audit_time),
            report_time: chrono::Utc::now().to_string(),
            audit_result: audit_result.clone(),
            summary: self.generate_summary(audit_result).await,
            findings,
            recommendations,
            risk_assessment,
            historical_comparison,
        };

        // 保存报告
        let report_json = serde_json::to_string_pretty(&report)?;
        std::fs::write(&report_filename, report_json)
            .map_err(|e| format!("保存报告失败: {}", e))?;

        Ok(report_filename)
    }

    /// 生成详细发现
    async fn generate_findings(
        &self,
        vulnerabilities: &Vec<super::scanner::SecurityVulnerability>,
    ) -> Vec<DetailedFinding> {
        let mut findings = Vec::new();

        for (index, vuln) in vulnerabilities.iter().enumerate() {
            let finding = DetailedFinding {
                finding_id: format!("finding-{}", index),
                vulnerability: vuln.clone(),
                detailed_description: format!(
                    "{}\n\n受影响组件: {}",
                    vuln.description,
                    vuln.affected_components.join(", ")
                ),
                impact_analysis: self.analyze_impact(vuln),
                remediation_suggestions: vuln.remediation.clone(),
                priority: self.calculate_priority(&vuln.severity),
            };
            findings.push(finding);
        }

        findings
    }

    /// 分析影响
    fn analyze_impact(&self, vuln: &super::scanner::SecurityVulnerability) -> String {
        match vuln.severity {
            super::scanner::VulnerabilitySeverity::Critical => {
                "可能导致系统完全被控制，数据泄露或服务中断".to_string()
            }
            super::scanner::VulnerabilitySeverity::High => {
                "可能导致部分系统功能被控制，敏感信息泄露".to_string()
            }
            super::scanner::VulnerabilitySeverity::Medium => {
                "可能导致系统功能异常，非敏感信息泄露".to_string()
            }
            super::scanner::VulnerabilitySeverity::Low => {
                "可能导致系统性能下降，用户体验受损".to_string()
            }
            super::scanner::VulnerabilitySeverity::Info => {
                "系统配置问题，不直接影响安全性".to_string()
            }
        }
    }

    /// 计算优先级
    fn calculate_priority(&self, severity: &super::scanner::VulnerabilitySeverity) -> String {
        match severity {
            super::scanner::VulnerabilitySeverity::Critical => "紧急".to_string(),
            super::scanner::VulnerabilitySeverity::High => "高".to_string(),
            super::scanner::VulnerabilitySeverity::Medium => "中".to_string(),
            super::scanner::VulnerabilitySeverity::Low => "低".to_string(),
            super::scanner::VulnerabilitySeverity::Info => "信息".to_string(),
        }
    }

    /// 生成建议
    async fn generate_recommendations(
        &self,
        vulnerabilities: &Vec<super::scanner::SecurityVulnerability>,
    ) -> Vec<String> {
        let mut recommendations = Vec::new();

        // 按漏洞类型分组
        let mut by_type = std::collections::HashMap::new();
        for vuln in vulnerabilities {
            by_type
                .entry(vuln.vulnerability_type.clone())
                .or_insert_with(Vec::new)
                .push(vuln);
        }

        // 生成通用建议
        recommendations.push("定期进行安全审计，及时发现和修复漏洞".to_string());
        recommendations.push("保持系统和依赖组件的更新".to_string());
        recommendations.push("实施安全编码规范，提高代码质量".to_string());
        recommendations.push("加强安全意识培训，提高团队安全意识".to_string());

        // 生成针对特定类型漏洞的建议
        for (vuln_type, vulns) in by_type {
            if vulns.len() > 3 {
                // 如果某种类型的漏洞数量较多
                match vuln_type {
                    super::scanner::ScanType::SqlInjection => {
                        recommendations.push("重点修复SQL注入漏洞，使用参数化查询".to_string());
                    }
                    super::scanner::ScanType::Xss => {
                        recommendations.push("重点修复XSS漏洞，实施输入验证和输出编码".to_string());
                    }
                    super::scanner::ScanType::Authentication => {
                        recommendations.push("加强身份验证机制，实施多因素认证".to_string());
                    }
                    _ => {}
                }
            }
        }

        recommendations
    }

    /// 生成风险评估
    async fn generate_risk_assessment(
        &self,
        vulnerabilities: &Vec<super::scanner::SecurityVulnerability>,
    ) -> RiskAssessment {
        let mut critical_count = 0;
        let mut high_count = 0;
        let mut medium_count = 0;

        for vuln in vulnerabilities {
            match vuln.severity {
                super::scanner::VulnerabilitySeverity::Critical => critical_count += 1,
                super::scanner::VulnerabilitySeverity::High => high_count += 1,
                super::scanner::VulnerabilitySeverity::Medium => medium_count += 1,
                _ => {}
            }
        }

        // 计算风险评分
        let risk_score = (critical_count as f64 * 10.0)
            + (high_count as f64 * 5.0)
            + (medium_count as f64 * 2.0);

        // 确定整体风险级别
        let overall_risk = if risk_score >= 50.0 {
            "高"
        } else if risk_score >= 20.0 {
            "中"
        } else {
            "低"
        };

        // 生成关键风险点
        let mut critical_risks = Vec::new();
        for vuln in vulnerabilities {
            if vuln.severity == super::scanner::VulnerabilitySeverity::Critical {
                critical_risks.push(vuln.name.clone());
            }
        }

        RiskAssessment {
            overall_risk: overall_risk.to_string(),
            risk_score,
            critical_risks,
            risk_trend: "未知".to_string(), // 实际应用中应该与历史数据对比
            compliance_status: "部分合规".to_string(), // 实际应用中应该根据具体合规标准评估
        }
    }

    /// 生成历史对比
    async fn generate_historical_comparison(
        &self,
        audit_result: &SecurityAuditResult,
    ) -> Result<HistoricalComparison, Box<dyn std::error::Error>> {
        let audit_history = self.audit_history.read().await;

        if audit_history.len() < 2 {
            return Err("历史数据不足，无法生成对比".into());
        }

        // 获取上一次审计结果
        let previous_audit = audit_history[audit_history.len() - 2].clone();

        // 计算漏洞变化
        let mut changes_by_severity = std::collections::HashMap::new();
        let mut changes_by_type = std::collections::HashMap::new();

        // 计算按严重程度的变化
        for (severity, count) in &audit_result.statistics.vulnerabilities_by_severity {
            let previous_count = previous_audit
                .statistics
                .vulnerabilities_by_severity
                .get(severity)
                .unwrap_or(&0);
            changes_by_severity
                .insert(severity.clone(), (*count as i32) - (*previous_count as i32));
        }

        // 计算按类型的变化
        for (vuln_type, count) in &audit_result.statistics.vulnerabilities_by_type {
            let previous_count = previous_audit
                .statistics
                .vulnerabilities_by_type
                .get(vuln_type)
                .unwrap_or(&0);
            changes_by_type.insert(
                vuln_type.clone(),
                (*count as i32) - (*previous_count as i32),
            );
        }

        // 计算总变化
        let total_change = audit_result.statistics.total_vulnerabilities as i32
            - previous_audit.statistics.total_vulnerabilities as i32;

        // 计算风险变化
        let current_risk = (*audit_result
            .statistics
            .vulnerabilities_by_severity
            .get(&super::scanner::VulnerabilitySeverity::Critical)
            .unwrap_or(&0) as f64
            * 10.0)
            + (*audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::High)
                .unwrap_or(&0) as f64
                * 5.0)
            + (*audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Medium)
                .unwrap_or(&0) as f64
                * 2.0);

        let previous_risk = (*previous_audit
            .statistics
            .vulnerabilities_by_severity
            .get(&super::scanner::VulnerabilitySeverity::Critical)
            .unwrap_or(&0) as f64
            * 10.0)
            + (*previous_audit
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::High)
                .unwrap_or(&0) as f64
                * 5.0)
            + (*previous_audit
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Medium)
                .unwrap_or(&0) as f64
                * 2.0);

        let risk_change = current_risk - previous_risk;

        // 计算修复率
        let fixed_count = audit_result.statistics.fixed_vulnerabilities;
        let previous_total = previous_audit.statistics.total_vulnerabilities;
        let fix_rate = if previous_total > 0 {
            (fixed_count as f64 / previous_total as f64) * 100.0
        } else {
            0.0
        };

        // 确定新增和已修复的漏洞
        let new_vulnerabilities = Vec::new();
        let fixed_vulnerabilities = Vec::new();

        // 这里应该根据漏洞ID对比，实际应用中需要更复杂的逻辑

        Ok(HistoricalComparison {
            previous_audit_id: previous_audit.audit_id,
            vulnerability_changes: VulnerabilityChanges {
                total_change,
                changes_by_severity,
                changes_by_type,
            },
            risk_change,
            fix_rate,
            new_vulnerabilities,
            fixed_vulnerabilities,
        })
    }

    /// 生成摘要
    async fn generate_summary(&self, audit_result: &SecurityAuditResult) -> String {
        format!(
            "本次安全审计于{}完成，扫描了{}个目标，发现了{}个漏洞。其中严重漏洞{}个，高危漏洞{}个，中危漏洞{}个，低危漏洞{}个，信息类漏洞{}个。审计持续时间{}秒。",
            audit_result.audit_time,
            audit_result.targets.len(),
            audit_result.statistics.total_vulnerabilities,
            audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Critical)
                .unwrap_or(&0),
            audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::High)
                .unwrap_or(&0),
            audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Medium)
                .unwrap_or(&0),
            audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Low)
                .unwrap_or(&0),
            audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(&super::scanner::VulnerabilitySeverity::Info)
                .unwrap_or(&0),
            audit_result.duration
        )
    }

    /// 检查并发送告警
    async fn check_and_send_alerts(
        &self,
        audit_result: &SecurityAuditResult,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 检查是否达到告警阈值
        for (severity, threshold) in &self.config.alert_thresholds {
            let count = audit_result
                .statistics
                .vulnerabilities_by_severity
                .get(severity)
                .unwrap_or(&0);
            if *count > *threshold as usize {
                println!(
                    "告警: {} 级别的漏洞数量({})超过阈值({})",
                    self.severity_to_string(severity),
                    count,
                    threshold
                );
                // 实际应用中这里应该发送邮件、短信等告警
            }
        }

        Ok(())
    }

    /// 保存审计结果
    async fn save_audit_result(
        &self,
        audit_result: &SecurityAuditResult,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut audit_history = self.audit_history.write().await;
        audit_history.push(audit_result.clone());

        // 限制历史记录数量
        if audit_history.len() > 100 {
            // 保留最近100条记录
            let to_remove = audit_history.len() - 100;
            audit_history.drain(0..to_remove);
        }

        Ok(())
    }

    /// 清理旧的审计记录
    async fn cleanup_old_audit_history(&self) -> Result<(), Box<dyn std::error::Error>> {
        let cutoff_time =
            chrono::Utc::now() - chrono::Duration::days(self.config.history_days as i64);

        let mut audit_history = self.audit_history.write().await;
        audit_history.retain(|audit| {
            let audit_time =
                chrono::DateTime::parse_from_rfc3339(&audit.audit_time.replace(" ", "T"))
                    .unwrap_or(chrono::Utc::now().into());
            audit_time > cutoff_time
        });

        Ok(())
    }

    /// 将严重程度转换为字符串
    fn severity_to_string(&self, severity: &super::scanner::VulnerabilitySeverity) -> String {
        match severity {
            super::scanner::VulnerabilitySeverity::Critical => "严重",
            super::scanner::VulnerabilitySeverity::High => "高危",
            super::scanner::VulnerabilitySeverity::Medium => "中危",
            super::scanner::VulnerabilitySeverity::Low => "低危",
            super::scanner::VulnerabilitySeverity::Info => "信息",
        }
        .to_string()
    }

    /// 获取审计历史
    pub async fn get_audit_history(
        &self,
    ) -> Result<Vec<SecurityAuditResult>, Box<dyn std::error::Error>> {
        let audit_history = self.audit_history.read().await;
        Ok(audit_history.clone())
    }

    /// 获取漏洞跟踪信息
    pub async fn get_vulnerability_tracking(
        &self,
    ) -> Result<std::collections::HashMap<String, VulnerabilityTracking>, Box<dyn std::error::Error>>
    {
        let tracking = self.vulnerability_tracking.read().await;
        Ok(tracking.clone())
    }

    /// 标记漏洞为已修复
    pub async fn mark_vulnerability_fixed(
        &self,
        vulnerability_id: &str,
        fix_method: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut tracking = self.vulnerability_tracking.write().await;

        if let Some(vuln_tracking) = tracking.get_mut(vulnerability_id) {
            vuln_tracking.status = VulnerabilityStatus::Fixed;
            vuln_tracking.fixed_at = Some(chrono::Utc::now().to_string());
            vuln_tracking.fix_method = Some(fix_method.to_string());
            vuln_tracking.fix_attempts += 1;
        } else {
            return Err(format!("漏洞不存在: {}", vulnerability_id).into());
        }

        Ok(())
    }

    /// 验证漏洞修复
    pub async fn verify_vulnerability_fix(
        &self,
        vulnerability_id: &str,
        verified: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut tracking = self.vulnerability_tracking.write().await;

        if let Some(vuln_tracking) = tracking.get_mut(vulnerability_id) {
            vuln_tracking.verification_status = Some(if verified {
                VerificationStatus::Verified
            } else {
                VerificationStatus::Failed
            });
            vuln_tracking.verified_at = Some(chrono::Utc::now().to_string());
        } else {
            return Err(format!("漏洞不存在: {}", vulnerability_id).into());
        }

        Ok(())
    }
}
