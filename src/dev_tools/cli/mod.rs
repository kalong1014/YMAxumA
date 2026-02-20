//! CLI管理器模块
//! 
//! 提供命令行工具的定义、执行和帮助文档生成等功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;

/// CLI命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliCommand {
    pub name: String,
    pub description: String,
    pub usage: String,
    pub arguments: Vec<CliArgument>,
    pub options: Vec<CliOption>,
    pub subcommands: Vec<CliCommand>,
    pub handler: Option<String>,
    pub examples: Vec<String>,
}

/// CLI参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliArgument {
    pub name: String,
    pub description: String,
    pub required: bool,
    pub default_value: Option<String>,
    pub value_name: String,
}

/// CLI选项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliOption {
    pub short: Option<char>,
    pub long: String,
    pub description: String,
    pub required: bool,
    pub default_value: Option<String>,
    pub value_name: Option<String>,
}

/// CLI执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliExecutionResult {
    pub command: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub exit_code: i32,
    pub duration_ms: u64,
}

/// CLI配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliConfig {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub license: Option<String>,
    pub commands: Vec<CliCommand>,
}

/// CLI管理器
#[derive(Debug, Clone)]
pub struct CliManager {
    config: CliConfig,
    commands: HashMap<String, CliCommand>,
}

impl CliManager {
    /// 创建新的CLI管理器
    pub fn new() -> Self {
        let config = CliConfig {
            name: "ymaxum-cli".to_string(),
            version: "1.0.0".to_string(),
            description: "YMAxum Command Line Interface".to_string(),
            author: "YMAxum Team".to_string(),
            homepage: Some("https://ymaxum.com".to_string()),
            repository: Some("https://github.com/ymaxum/ymaxum-cli".to_string()),
            license: Some("MIT".to_string()),
            commands: Vec::new(),
        };

        Self {
            config,
            commands: HashMap::new(),
        }
    }

    /// 初始化CLI管理器
    pub async fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 初始化CLI管理器
        self.register_default_commands().await?;
        Ok(())
    }

    /// 注册默认命令
    async fn register_default_commands(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 注册默认命令
        let commands = vec![
            CliCommand {
                name: "help".to_string(),
                description: "显示帮助信息".to_string(),
                usage: "help [command]".to_string(),
                arguments: vec![CliArgument {
                    name: "command".to_string(),
                    description: "命令名称".to_string(),
                    required: false,
                    default_value: None,
                    value_name: "COMMAND".to_string(),
                }],
                options: vec![],
                subcommands: vec![],
                handler: Some("help_handler".to_string()),
                examples: vec!["help", "help build"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
            },
            CliCommand {
                name: "version".to_string(),
                description: "显示版本信息".to_string(),
                usage: "version".to_string(),
                arguments: vec![],
                options: vec![],
                subcommands: vec![],
                handler: Some("version_handler".to_string()),
                examples: vec!["version"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
            },
            CliCommand {
                name: "build".to_string(),
                description: "构建项目".to_string(),
                usage: "build [options]".to_string(),
                arguments: vec![],
                options: vec![
                    CliOption {
                        short: Some('r'),
                        long: "release".to_string(),
                        description: "发布模式构建".to_string(),
                        required: false,
                        default_value: Some("false".to_string()),
                        value_name: None,
                    },
                    CliOption {
                        short: Some('t'),
                        long: "target".to_string(),
                        description: "目标平台".to_string(),
                        required: false,
                        default_value: None,
                        value_name: Some("TARGET".to_string()),
                    },
                ],
                subcommands: vec![],
                handler: Some("build_handler".to_string()),
                examples: vec!["build", "build --release"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
            },
            CliCommand {
                name: "test".to_string(),
                description: "运行测试".to_string(),
                usage: "test [options]".to_string(),
                arguments: vec![],
                options: vec![
                    CliOption {
                        short: Some('v'),
                        long: "verbose".to_string(),
                        description: "详细输出".to_string(),
                        required: false,
                        default_value: Some("false".to_string()),
                        value_name: None,
                    },
                    CliOption {
                        short: Some('p'),
                        long: "pattern".to_string(),
                        description: "测试模式".to_string(),
                        required: false,
                        default_value: None,
                        value_name: Some("PATTERN".to_string()),
                    },
                ],
                subcommands: vec![],
                handler: Some("test_handler".to_string()),
                examples: vec!["test", "test --verbose"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
            },
            CliCommand {
                name: "plugin".to_string(),
                description: "插件管理".to_string(),
                usage: "plugin [subcommand]".to_string(),
                arguments: vec![],
                options: vec![],
                subcommands: vec![
                    CliCommand {
                        name: "list".to_string(),
                        description: "列出所有插件".to_string(),
                        usage: "plugin list".to_string(),
                        arguments: vec![],
                        options: vec![],
                        subcommands: vec![],
                        handler: Some("plugin_list_handler".to_string()),
                        examples: vec!["plugin list"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
                    },
                    CliCommand {
                        name: "install".to_string(),
                        description: "安装插件".to_string(),
                        usage: "plugin install <name>".to_string(),
                        arguments: vec![CliArgument {
                            name: "name".to_string(),
                            description: "插件名称".to_string(),
                            required: true,
                            default_value: None,
                            value_name: "NAME".to_string(),
                        }],
                        options: vec![],
                        subcommands: vec![],
                        handler: Some("plugin_install_handler".to_string()),
                        examples: vec!["plugin install auth"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
                    },
                    CliCommand {
                        name: "uninstall".to_string(),
                        description: "卸载插件".to_string(),
                        usage: "plugin uninstall <name>".to_string(),
                        arguments: vec![CliArgument {
                            name: "name".to_string(),
                            description: "插件名称".to_string(),
                            required: true,
                            default_value: None,
                            value_name: "NAME".to_string(),
                        }],
                        options: vec![],
                        subcommands: vec![],
                        handler: Some("plugin_uninstall_handler".to_string()),
                        examples: vec!["plugin uninstall auth"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
                    },
                ],
                handler: None,
                examples: vec!["plugin list", "plugin install auth"].into_iter().map(|s| format!("{} {}", self.config.name, s)).collect(),
            },
        ];

        for command in commands {
            self.register_command(command).await?;
        }

        Ok(())
    }

    /// 注册命令
    pub async fn register_command(&mut self, command: CliCommand) -> Result<(), Box<dyn std::error::Error>> {
        self.commands.insert(command.name.clone(), command);
        Ok(())
    }

    /// 执行命令
    pub async fn execute_command(
        &self,
        command_name: &str,
        args: Vec<String>,
        options: HashMap<String, String>,
    ) -> Result<CliExecutionResult, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();

        // 查找命令
        if let Some(command) = self.commands.get(command_name) {
            // 模拟命令执行
            let result = self.execute_command_handler(command, args, options).await?;
            let duration = start_time.elapsed().as_millis() as u64;

            Ok(CliExecutionResult {
                command: command_name.to_string(),
                success: result.success,
                output: result.output,
                error: result.error,
                exit_code: result.exit_code,
                duration_ms: duration,
            })
        } else {
            Err(format!("Command not found: {}", command_name).into())
        }
    }

    /// 执行命令处理器
    async fn execute_command_handler(
        &self,
        command: &CliCommand,
        args: Vec<String>,
        options: HashMap<String, String>,
    ) -> Result<CliExecutionResult, Box<dyn std::error::Error>> {
        // 模拟命令执行
        match command.name.as_str() {
            "help" => {
                let output = if args.is_empty() {
                    self.generate_help_text().await
                } else {
                    self.generate_command_help_text(args[0].as_str()).await
                };
                Ok(CliExecutionResult {
                    command: command.name.clone(),
                    success: true,
                    output,
                    error: None,
                    exit_code: 0,
                    duration_ms: 0,
                })
            }
            "version" => {
                let output = format!("{} {}\n{}\nAuthor: {}", self.config.name, self.config.version, self.config.description, self.config.author);
                Ok(CliExecutionResult {
                    command: command.name.clone(),
                    success: true,
                    output,
                    error: None,
                    exit_code: 0,
                    duration_ms: 0,
                })
            }
            "build" => {
                let release = options.get("release").unwrap_or(&"false".to_string()) == "true";
                let target = options.get("target");

                let mut cmd = Command::new("cargo");
                cmd.arg("build");
                if release {
                    cmd.arg("--release");
                }
                if let Some(target) = target {
                    // 验证target参数，防止命令注入
                    if target.contains(' ') || target.contains('|') || target.contains('&') || target.contains(';') {
                        return Err("Invalid target parameter".into());
                    }
                    cmd.arg("--target").arg(target);
                }

                let output = cmd.output()?;
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();

                Ok(CliExecutionResult {
                    command: command.name.clone(),
                    success: output.status.success(),
                    output: stdout,
                    error: if stderr.is_empty() { None } else { Some(stderr) },
                    exit_code: output.status.code().unwrap_or(1),
                    duration_ms: 0,
                })
            }
            "test" => {
                let verbose = options.get("verbose").unwrap_or(&"false".to_string()) == "true";
                let pattern = options.get("pattern");

                let mut cmd = Command::new("cargo");
                cmd.arg("test");
                if verbose {
                    cmd.arg("--verbose");
                }
                if let Some(pattern) = pattern {
                    // 验证pattern参数，防止命令注入
                    if pattern.contains(' ') || pattern.contains('|') || pattern.contains('&') || pattern.contains(';') {
                        return Err("Invalid pattern parameter".into());
                    }
                    cmd.arg(pattern);
                }

                let output = cmd.output()?;
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();

                Ok(CliExecutionResult {
                    command: command.name.clone(),
                    success: output.status.success(),
                    output: stdout,
                    error: if stderr.is_empty() { None } else { Some(stderr) },
                    exit_code: output.status.code().unwrap_or(1),
                    duration_ms: 0,
                })
            }
            _ => {
                Ok(CliExecutionResult {
                    command: command.name.clone(),
                    success: true,
                    output: format!("Command {} executed successfully", command.name),
                    error: None,
                    exit_code: 0,
                    duration_ms: 0,
                })
            }
        }
    }

    /// 生成帮助文本
    async fn generate_help_text(&self) -> String {
        let mut help_text = format!("{}\n{}\nVersion: {}\nAuthor: {}\n\nUsage:\n  {} [command] [arguments] [options]\n\nCommands:\n",
            self.config.name,
            self.config.description,
            self.config.version,
            self.config.author,
            self.config.name
        );

        for (name, command) in &self.commands {
            help_text.push_str(&format!("  {:12} {}\n", name, command.description));
        }

        help_text.push_str(&format!("\nUse '{} help <command>' to get help for a specific command.\n", self.config.name));
        help_text
    }

    /// 生成命令帮助文本
    async fn generate_command_help_text(&self, command_name: &str) -> String {
        if let Some(command) = self.commands.get(command_name) {
            let mut help_text = format!("Usage:\n  {} {}\n\nDescription:\n  {}\n",
                self.config.name,
                command.usage,
                command.description
            );

            if !command.arguments.is_empty() {
                help_text.push_str("\nArguments:\n");
                for arg in &command.arguments {
                    help_text.push_str(&format!("  {:12} {}\n", arg.name, arg.description));
                    if let Some(default) = &arg.default_value {
                        help_text.push_str(&format!("                  Default: {}\n", default));
                    }
                }
            }

            if !command.options.is_empty() {
                help_text.push_str("\nOptions:\n");
                for opt in &command.options {
                    let mut opt_text = "  ".to_string();
                    if let Some(short) = opt.short {
                        opt_text.push_str(&format!("-{short}, "));
                    } else {
                        opt_text.push_str("    ");
                    }
                    opt_text.push_str(&format!("--{}", opt.long));
                    if let Some(value_name) = &opt.value_name {
                        opt_text.push_str(&format!(" <{}}", value_name));
                    }
                    opt_text.push_str(&format!("{:12} {}", "", opt.description));
                    help_text.push_str(&format!("{}\n", opt_text));
                    if let Some(default) = &opt.default_value {
                        help_text.push_str(&format!("                  Default: {}\n", default));
                    }
                }
            }

            if !command.examples.is_empty() {
                help_text.push_str("\nExamples:\n");
                for example in &command.examples {
                    help_text.push_str(&format!("  {}\n", example));
                }
            }

            help_text
        } else {
            format!("Command not found: {}", command_name)
        }
    }

    /// 获取命令
    pub async fn get_command(&self, command_name: &str) -> Option<CliCommand> {
        self.commands.get(command_name).cloned()
    }

    /// 获取所有命令
    pub async fn get_all_commands(&self) -> Vec<CliCommand> {
        self.commands.values().cloned().collect()
    }

    /// 更新命令
    pub async fn update_command(&mut self, command: CliCommand) -> Result<(), Box<dyn std::error::Error>> {
        if self.commands.contains_key(&command.name) {
            self.commands.insert(command.name.clone(), command);
            Ok(())
        } else {
            Err(format!("Command not found: {}", command.name).into())
        }
    }

    /// 删除命令
    pub async fn delete_command(&mut self, command_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if self.commands.remove(command_name).is_some() {
            Ok(())
        } else {
            Err(format!("Command not found: {}", command_name).into())
        }
    }

    /// 生成命令行工具
    pub async fn generate_cli_tool(
        &self,
        output_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 生成命令行工具
        println!("Generating CLI tool at {}", output_path);
        Ok(())
    }
}