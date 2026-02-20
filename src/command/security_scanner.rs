//! 安全扫描命令
//! 用于自动化安全扫描和漏洞评估

use clap::Parser;
use log::info;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use chrono;

use crate::security::scanner::ScanStatistics;
use crate::security::{
    ScanScope, ScanType, SecurityScanConfig, SecurityScanner, VulnerabilitySeverity,
};

/// 安全扫描命令参数
#[derive(Parser, Debug)]
pub struct SecurityScannerCommand {
    /// 扫描目标
    #[arg(short, long, default_value = ".")]
    pub target: String,

    /// 输出目录
    #[arg(short, long, default_value = "./security_results")]
    pub output_dir: String,

    /// 扫描类型
    #[arg(short, long, default_value = "comprehensive")]
    pub scan_type: String,

    /// 是否启用深度扫描
    #[arg(short, long, default_value = "false")]
    pub deep_scan: bool,

    /// 超时时间（秒）
    #[arg(short, long, default_value = "300")]
    pub timeout: u64,

    /// 输出格式
    #[arg(short, long, default_value = "all")]
    pub output_format: String,

    /// 最小严重级别
    #[arg(short, long, default_value = "low")]
    pub min_severity: String,
}

impl SecurityScannerCommand {
    /// 执行安全扫描命令
    pub async fn execute(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("开始执行安全扫描命令");
        info!("扫描目标: {}", self.target);
        info!("输出目录: {}", self.output_dir);
        info!("扫描类型: {}", self.scan_type);
        info!("深度扫描: {}", self.deep_scan);
        info!("超时时间: {}秒", self.timeout);

        // 确保输出目录存在
        let output_path = Path::new(&self.output_dir);
        if !output_path.exists() {
            std::fs::create_dir_all(output_path)?;
            info!("创建输出目录: {}", self.output_dir);
        }

        let start_time = Instant::now();

        // 步骤 1：配置安全扫描
        info!("步骤 1：配置安全扫描...");
        let config = self.create_scan_config()?;

        // 步骤 2：执行安全扫描
        info!("步骤 2：执行安全扫描...");
        let mut scanner = SecurityScanner::new(config);
        let _ = scanner.scan_async(&self.target).await;

        // 步骤 3：分析扫描结果
        info!("步骤 3：分析扫描结果...");
        let results = scanner.get_scan_results();
        let statistics = scanner.get_scan_stats();

        // 步骤 4：生成安全报告
        info!("步骤 4：生成安全报告...");
        self.generate_security_report(results, statistics, start_time.elapsed())?;

        // 步骤 5：导出扫描结果
        info!("步骤 5：导出扫描结果...");
        self.export_scan_results(results, statistics)?;

        info!("安全扫描命令执行完成！");
        info!("生成的文件保存在: {}", self.output_dir);

        Ok(())
    }

    /// 创建扫描配置
    fn create_scan_config(&self) -> Result<SecurityScanConfig, Box<dyn std::error::Error>> {
        let mut scan_types = vec![];

        // 根据扫描类型配置要执行的扫描
        match self.scan_type.as_str() {
            "comprehensive" => {
                // 执行所有类型的扫描
                scan_types.push(ScanType::SqlInjection);
                scan_types.push(ScanType::Xss);
                scan_types.push(ScanType::Csrf);
                scan_types.push(ScanType::Authentication);
                scan_types.push(ScanType::Authorization);
                scan_types.push(ScanType::InformationDisclosure);
                scan_types.push(ScanType::DependencyVulnerabilities);
                scan_types.push(ScanType::InsecureDirectObjectReference);
                scan_types.push(ScanType::SecurityMisconfiguration);
                scan_types.push(ScanType::ServerSideRequestForgery);
                scan_types.push(ScanType::FileInclusion);
            }
            "web" => {
                // 仅执行Web相关的扫描
                scan_types.push(ScanType::SqlInjection);
                scan_types.push(ScanType::Xss);
                scan_types.push(ScanType::Csrf);
                scan_types.push(ScanType::Authentication);
                scan_types.push(ScanType::Authorization);
                scan_types.push(ScanType::InformationDisclosure);
                scan_types.push(ScanType::ServerSideRequestForgery);
            }
            "code" => {
                // 仅执行代码相关的扫描
                scan_types.push(ScanType::InsecureDirectObjectReference);
                scan_types.push(ScanType::SecurityMisconfiguration);
                scan_types.push(ScanType::FileInclusion);
            }
            "dependency" => {
                // 仅执行依赖相关的扫描
                scan_types.push(ScanType::DependencyVulnerabilities);
            }
            _ => {
                // 默认执行基础扫描
                scan_types.push(ScanType::SqlInjection);
                scan_types.push(ScanType::Xss);
                scan_types.push(ScanType::Authentication);
                scan_types.push(ScanType::InformationDisclosure);
            }
        }

        let config = SecurityScanConfig {
            scan_types,
            scan_scope: ScanScope::Full,
            scan_timeout: self.timeout,
            enable_deep_scan: self.deep_scan,
        };

        Ok(config)
    }

    /// 生成安全报告
    fn generate_security_report(
        &self,
        results: &[crate::security::SecurityVulnerability],
        statistics: &ScanStatistics,
        duration: std::time::Duration,
    ) -> Result<(), Box<dyn std::error::Error>> {
        info!("生成安全报告...");

        let report = self.generate_report_content(results, statistics, duration);

        // 保存安全报告
        let report_path = Path::new(&self.output_dir).join("security_report.md");
        let mut file = File::create(report_path)?;
        file.write_all(report.as_bytes())?;

        info!("安全报告已生成");
        Ok(())
    }

    /// 导出扫描结果
    fn export_scan_results(
        &self,
        results: &[crate::security::SecurityVulnerability],
        _statistics: &ScanStatistics,
    ) -> Result<(), Box<dyn std::error::Error>> {
        info!("导出扫描结果...");

        // 导出为JSON格式
        let json_path = Path::new(&self.output_dir).join("scan_results.json");
        let mut json_file = File::create(json_path)?;
        serde_json::to_writer_pretty(&mut json_file, &results)?;

        // 导出为CSV格式
        let csv_path = Path::new(&self.output_dir).join("scan_results.csv");
        let mut csv_file = File::create(csv_path)?;

        // 写入CSV头部
        csv_file.write_all(b"ID,Type,Severity,Location,Description,Solution\n")?;

        // 写入CSV数据
        for (index, vuln) in results.iter().enumerate() {
            let remediation = vuln.remediation.join(", ");
            let line = format!(
                "{},{},{},{},{},{}\n",
                index + 1,
                self.get_vuln_type_string(&vuln.vulnerability_type),
                self.get_severity_string(&vuln.severity),
                vuln.location,
                vuln.description.replace(",", " "),
                remediation.replace(",", " ")
            );
            csv_file.write_all(line.as_bytes())?;
        }

        info!("扫描结果已导出");
        Ok(())
    }

    /// 生成报告内容
    fn generate_report_content(
        &self,
        results: &[crate::security::SecurityVulnerability],
        statistics: &ScanStatistics,
        duration: std::time::Duration,
    ) -> String {
        let mut report = String::new();

        report.push_str("# YMAxum 框架安全扫描报告\n\n");
        report.push_str(&format!("## 报告生成日期\n{}\n\n", chrono::Local::now()));
        report.push_str(&format!(
            "## 扫描耗时\n{:.2} 秒\n\n",
            duration.as_secs_f64()
        ));

        // 扫描信息
        report.push_str("## 扫描信息\n");
        report.push_str(&format!("- 扫描目标: {}\n", self.target));
        report.push_str(&format!("- 扫描类型: {}\n", self.scan_type));
        report.push_str(&format!("- 深度扫描: {}\n", self.deep_scan));
        report.push_str(&format!("- 超时时间: {}秒\n\n", self.timeout));

        // 扫描统计
        report.push_str("## 扫描统计\n");
        report.push_str(&format!("- 总扫描项: {}\n", statistics.total_scanned));
        report.push_str(&format!(
            "- 发现漏洞: {}\n",
            statistics.vulnerabilities_found
        ));
        report.push_str(&format!("- 严重漏洞: {}\n", statistics.critical_count));
        report.push_str(&format!("- 高危漏洞: {}\n", statistics.high_count));
        report.push_str(&format!("- 中危漏洞: {}\n", statistics.medium_count));
        report.push_str(&format!("- 低危漏洞: {}\n", statistics.low_count));
        report.push_str(&format!("- 信息漏洞: {}\n\n", statistics.info_count));

        // 漏洞详情
        report.push_str("## 漏洞详情\n");

        if results.is_empty() {
            report.push_str("### 未发现漏洞\n");
            report.push_str("- 扫描完成，未发现安全漏洞\n\n");
        } else {
            // 按严重程度分组
            let critical_vulns: Vec<_> = results
                .iter()
                .filter(|v| v.severity == VulnerabilitySeverity::Critical)
                .collect();
            let high_vulns: Vec<_> = results
                .iter()
                .filter(|v| v.severity == VulnerabilitySeverity::High)
                .collect();
            let medium_vulns: Vec<_> = results
                .iter()
                .filter(|v| v.severity == VulnerabilitySeverity::Medium)
                .collect();
            let low_vulns: Vec<_> = results
                .iter()
                .filter(|v| v.severity == VulnerabilitySeverity::Low)
                .collect();

            // 严重漏洞
            if !critical_vulns.is_empty() {
                report.push_str("### 严重漏洞\n");
                for (index, vuln) in critical_vulns.iter().enumerate() {
                    let remediation = vuln.remediation.join(", ");
                    report.push_str(&format!(
                        "#### {}. {} ({})\n",
                        index + 1,
                        self.get_vuln_type_string(&vuln.vulnerability_type),
                        self.get_severity_string(&vuln.severity)
                    ));
                    report.push_str(&format!("- 位置: {}\n", vuln.location));
                    report.push_str(&format!("- 描述: {}\n", vuln.description));
                    report.push_str(&format!("- 解决方案: {}\n\n", remediation));
                }
            }

            // 高危漏洞
            if !high_vulns.is_empty() {
                report.push_str("### 高危漏洞\n");
                for (index, vuln) in high_vulns.iter().enumerate() {
                    let remediation = vuln.remediation.join(", ");
                    report.push_str(&format!(
                        "#### {}. {} ({})\n",
                        index + 1,
                        self.get_vuln_type_string(&vuln.vulnerability_type),
                        self.get_severity_string(&vuln.severity)
                    ));
                    report.push_str(&format!("- 位置: {}\n", vuln.location));
                    report.push_str(&format!("- 描述: {}\n", vuln.description));
                    report.push_str(&format!("- 解决方案: {}\n\n", remediation));
                }
            }

            // 中危漏洞
            if !medium_vulns.is_empty() {
                report.push_str("### 中危漏洞\n");
                for (index, vuln) in medium_vulns.iter().enumerate() {
                    let remediation = vuln.remediation.join(", ");
                    report.push_str(&format!(
                        "#### {}. {} ({})\n",
                        index + 1,
                        self.get_vuln_type_string(&vuln.vulnerability_type),
                        self.get_severity_string(&vuln.severity)
                    ));
                    report.push_str(&format!("- 位置: {}\n", vuln.location));
                    report.push_str(&format!("- 描述: {}\n", vuln.description));
                    report.push_str(&format!("- 解决方案: {}\n\n", remediation));
                }
            }

            // 低危漏洞
            if !low_vulns.is_empty() {
                report.push_str("### 低危漏洞\n");
                for (index, vuln) in low_vulns.iter().enumerate() {
                    let remediation = vuln.remediation.join(", ");
                    report.push_str(&format!(
                        "#### {}. {} ({})\n",
                        index + 1,
                        self.get_vuln_type_string(&vuln.vulnerability_type),
                        self.get_severity_string(&vuln.severity)
                    ));
                    report.push_str(&format!("- 位置: {}\n", vuln.location));
                    report.push_str(&format!("- 描述: {}\n", vuln.description));
                    report.push_str(&format!("- 解决方案: {}\n\n", remediation));
                }
            }
        }

        // 安全建议
        report.push_str("## 安全建议\n");
        report.push_str("### 立即修复\n");
        if results.iter().any(|v| {
            v.severity == VulnerabilitySeverity::Critical
                || v.severity == VulnerabilitySeverity::High
        }) {
            report.push_str("- 立即修复所有严重和高危漏洞\n");
            report.push_str("- 优先处理认证和授权相关漏洞\n");
            report.push_str("- 检查并修复所有SQL注入和XSS漏洞\n");
        } else {
            report.push_str("- 未发现需要立即修复的严重漏洞\n");
        }

        report.push_str("\n### 定期维护\n");
        report.push_str("- 定期执行安全扫描\n");
        report.push_str("- 保持依赖库更新\n");
        report.push_str("- 实施安全编码规范\n");
        report.push_str("- 定期进行安全培训\n");

        report.push_str("\n### 安全最佳实践\n");
        report.push_str("- 使用参数化查询防止SQL注入\n");
        report.push_str("- 实施内容安全策略防止XSS\n");
        report.push_str("- 使用HTTPS保护数据传输\n");
        report.push_str("- 实施强密码策略和多因素认证\n");
        report.push_str("- 定期备份数据\n");

        report
    }

    /// 获取漏洞类型字符串
    fn get_vuln_type_string(&self, vuln_type: &ScanType) -> String {
        match vuln_type {
            ScanType::SqlInjection => "SQL注入",
            ScanType::Xss => "跨站脚本",
            ScanType::Csrf => "跨站请求伪造",
            ScanType::Authentication => "认证漏洞",
            ScanType::Authorization => "授权漏洞",
            ScanType::InformationDisclosure => "信息泄露",
            ScanType::DependencyVulnerabilities => "依赖漏洞",
            ScanType::InsecureDirectObjectReference => "不安全的直接对象引用",
            ScanType::SecurityMisconfiguration => "安全配置错误",
            ScanType::ServerSideRequestForgery => "服务器端请求伪造",
            ScanType::FileInclusion => "文件包含",
            _ => "其他漏洞",
        }
        .to_string()
    }

    /// 获取严重程度字符串
    fn get_severity_string(&self, severity: &VulnerabilitySeverity) -> String {
        match severity {
            VulnerabilitySeverity::Critical => "严重",
            VulnerabilitySeverity::High => "高危",
            VulnerabilitySeverity::Medium => "中危",
            VulnerabilitySeverity::Low => "低危",
            VulnerabilitySeverity::Info => "信息",
        }
        .to_string()
    }
}
