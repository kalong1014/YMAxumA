//! 代码生成器模块
//! 
//! 提供代码模板的生成、管理和定制等功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// 代码模板类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TemplateType {
    Api,
    Model,
    Controller,
    Service,
    Middleware,
    Config,
    Test,
    Documentation,
    Other,
}

/// 代码模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeTemplate {
    pub id: String,
    pub name: String,
    pub template_type: TemplateType,
    pub language: String,
    pub content: String,
    pub description: Option<String>,
    pub variables: Vec<TemplateVariable>,
    pub examples: Vec<String>,
}

/// 模板变量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateVariable {
    pub name: String,
    pub description: String,
    pub required: bool,
    pub default_value: Option<String>,
    pub validation: Option<String>,
}

/// 代码生成配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGenerationConfig {
    pub template_id: String,
    pub output_path: String,
    pub variables: HashMap<String, String>,
    pub overwrite: bool,
    pub format: bool,
    pub include_tests: bool,
    pub include_documentation: bool,
}

/// 代码生成结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGenerationResult {
    pub template_id: String,
    pub output_path: String,
    pub success: bool,
    pub files_generated: u32,
    pub message: Option<String>,
    pub duration_ms: u64,
}

/// 代码生成器
#[derive(Debug, Clone)]
pub struct CodeGenerator {
    templates: HashMap<String, CodeTemplate>,
    template_dir: String,
}

impl CodeGenerator {
    /// 创建新的代码生成器
    pub fn new() -> Self {
        Self {
            templates: HashMap::new(),
            template_dir: "./templates".to_string(),
        }
    }

    /// 初始化代码生成器
    pub async fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 初始化代码生成器
        self.load_templates().await?;
        Ok(())
    }

    /// 加载模板
    async fn load_templates(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 加载模板
        let template_dir = Path::new(&self.template_dir);
        if template_dir.exists() {
            // 加载目录中的模板
            println!("Loading templates from {}", self.template_dir);
        } else {
            // 创建模板目录
            fs::create_dir_all(template_dir)?;
            println!("Created template directory: {}", self.template_dir);
        }

        // 注册默认模板
        self.register_default_templates().await?;

        Ok(())
    }

    /// 注册默认模板
    async fn register_default_templates(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 注册默认模板
        let templates = vec![
            CodeTemplate {
                id: "rust-api".to_string(),
                name: "Rust API".to_string(),
                template_type: TemplateType::Api,
                language: "rust".to_string(),
                content: r#"use axum::{routing::get, Router};

pub fn router() -> Router {
    Router::new()
        .route("/api/{{endpoint}}", get(handler))
}

async fn handler() -> &'static str {
    "Hello, World!"
}
"#.to_string(),
                description: Some("Rust API template".to_string()),
                variables: vec![TemplateVariable {
                    name: "endpoint".to_string(),
                    description: "API endpoint".to_string(),
                    required: true,
                    default_value: Some("hello".to_string()),
                    validation: None,
                }],
                examples: vec!["rust-api".to_string()],
            },
            CodeTemplate {
                id: "rust-model".to_string(),
                name: "Rust Model".to_string(),
                template_type: TemplateType::Model,
                language: "rust".to_string(),
                content: r#"use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{Model}} {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}
"#.to_string(),
                description: Some("Rust model template".to_string()),
                variables: vec![TemplateVariable {
                    name: "Model".to_string(),
                    description: "Model name".to_string(),
                    required: true,
                    default_value: Some("User".to_string()),
                    validation: None,
                }],
                examples: vec!["rust-model".to_string()],
            },
            CodeTemplate {
                id: "rust-service".to_string(),
                name: "Rust Service".to_string(),
                template_type: TemplateType::Service,
                language: "rust".to_string(),
                content: r#"pub struct {{Service}}Service {
    // Service dependencies
}

impl {{Service}}Service {
    pub fn new() -> Self {
        Self {
            // Initialize dependencies
        }
    }

    pub async fn get_all(&self) -> Result<Vec<{{Service}}>, Box<dyn std::error::Error>> {
        // Implementation
        Ok(Vec::new())
    }

    pub async fn get_by_id(&self, id: &str) -> Result<{{Service}}, Box<dyn std::error::Error>> {
        // Implementation
        Err(Box::new(std::io::Error::new(std::io::ErrorKind::NotFound, "Not found")))
    }

    pub async fn create(&self, {{service}}: {{Service}}) -> Result<{{Service}}, Box<dyn std::error::Error>> {
        // Implementation
        Ok({{service}})
    }

    pub async fn update(&self, id: &str, {{service}}: {{Service}}) -> Result<{{Service}}, Box<dyn std::error::Error>> {
        // Implementation
        Ok({{service}})
    }

    pub async fn delete(&self, id: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Implementation
        Ok(())
    }
}
"#.to_string(),
                description: Some("Rust service template".to_string()),
                variables: vec![
                    TemplateVariable {
                        name: "Service".to_string(),
                        description: "Service name".to_string(),
                        required: true,
                        default_value: Some("User".to_string()),
                        validation: None,
                    },
                    TemplateVariable {
                        name: "service".to_string(),
                        description: "Service variable name".to_string(),
                        required: true,
                        default_value: Some("user".to_string()),
                        validation: None,
                    },
                ],
                examples: vec!["rust-service".to_string()],
            },
        ];

        for template in templates {
            self.register_template(template).await?;
        }

        Ok(())
    }

    /// 注册模板
    pub async fn register_template(&mut self, template: CodeTemplate) -> Result<(), Box<dyn std::error::Error>> {
        self.templates.insert(template.id.clone(), template);
        Ok(())
    }

    /// 生成代码
    pub async fn generate_code(
        &self,
        config: CodeGenerationConfig,
    ) -> Result<CodeGenerationResult, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();

        // 查找模板
        if let Some(template) = self.templates.get(&config.template_id) {
            // 渲染模板
            let rendered_content = self.render_template(template, &config.variables).await?;

            // 确保输出目录存在
            let output_path = Path::new(&config.output_path);
            if let Some(parent) = output_path.parent() {
                fs::create_dir_all(parent)?;
            }

            // 检查文件是否存在
            if output_path.exists() && !config.overwrite {
                return Err(format!("File already exists: {}", config.output_path).into());
            }

            // 写入文件
            fs::write(output_path, rendered_content)?;

            let duration = start_time.elapsed().as_millis() as u64;

            Ok(CodeGenerationResult {
                template_id: config.template_id,
                output_path: config.output_path,
                success: true,
                files_generated: 1,
                message: Some("Code generated successfully".to_string()),
                duration_ms: duration,
            })
        } else {
            Err(format!("Template not found: {}", config.template_id).into())
        }
    }

    /// 渲染模板
    async fn render_template(
        &self,
        template: &CodeTemplate,
        variables: &HashMap<String, String>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // 渲染模板
        let mut rendered = template.content.clone();

        for (name, value) in variables {
            let placeholder = format!("{{{{{}}}}}", name);
            rendered = rendered.replace(&placeholder, value);
        }

        Ok(rendered)
    }

    /// 获取模板
    pub async fn get_template(&self, template_id: &str) -> Option<CodeTemplate> {
        self.templates.get(template_id).cloned()
    }

    /// 获取所有模板
    pub async fn get_all_templates(&self) -> Vec<CodeTemplate> {
        self.templates.values().cloned().collect()
    }

    /// 更新模板
    pub async fn update_template(&mut self, template: CodeTemplate) -> Result<(), Box<dyn std::error::Error>> {
        if self.templates.contains_key(&template.id) {
            self.templates.insert(template.id.clone(), template);
            Ok(())
        } else {
            Err(format!("Template not found: {}", template.id).into())
        }
    }

    /// 删除模板
    pub async fn delete_template(&mut self, template_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if self.templates.remove(template_id).is_some() {
            Ok(())
        } else {
            Err(format!("Template not found: {}", template_id).into())
        }
    }

    /// 导出模板
    pub async fn export_template(
        &self,
        template_id: &str,
        output_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(template) = self.templates.get(template_id) {
            let content = serde_json::to_string_pretty(template)?;
            fs::write(output_path, content)?;
            Ok(())
        } else {
            Err(format!("Template not found: {}", template_id).into())
        }
    }

    /// 导入模板
    pub async fn import_template(
        &mut self,
        input_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(input_path)?;
        let template: CodeTemplate = serde_json::from_str(&content)?;
        self.register_template(template).await
    }
}