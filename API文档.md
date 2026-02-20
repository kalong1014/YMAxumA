# YMAxum 框架 API 文档

## 1. 概述

本文档详细描述 YMAxum 框架的 API 接口，包括核心框架 API、插件系统 API、场景适配系统 API、安全防护系统 API、运维管理系统 API、性能优化系统 API 等。本文档旨在帮助开发者了解和使用 YMAxum 框架的 API，加速应用开发。

## 2. 核心框架 API

### 2.1 应用初始化

#### 2.1.1 `AppState::new()`

**功能**：创建新的应用状态实例

**参数**：无

**返回值**：`AppState` 实例

**示例**：

```rust
use ymaxum::AppState;

let app_state = AppState::new();
```

#### 2.1.2 `init_app()`

**功能**：初始化应用

**参数**：
- `config_path`：配置文件路径（可选）

**返回值**：`Result<AppState, Error>`

**示例**：

```rust
use ymaxum::init_app;

let app_state = init_app().await?;
```

### 2.2 路由系统

#### 2.2.1 `Router::new()`

**功能**：创建新的路由实例

**参数**：无

**返回值**：`Router` 实例

**示例**：

```rust
use axum::Router;

let router = Router::new();
```

#### 2.2.2 `Router::route()`

**功能**：添加路由

**参数**：
- `path`：路由路径
- `method_handler`：HTTP 方法和处理函数

**返回值**：`Router` 实例

**示例**：

```rust
use axum::{Router, routing::get};

let router = Router::new()
    .route("/", get(root_handler))
    .route("/health", get(health_handler));
```

#### 2.2.3 `Router::with_state()`

**功能**：设置路由状态

**参数**：
- `state`：应用状态

**返回值**：`Router` 实例

**示例**：

```rust
use axum::Router;
use ymaxum::AppState;

let app_state = AppState::new();
let router = Router::new()
    .with_state(app_state);
```

### 2.3 中间件

#### 2.3.1 `middleware::logger()`

**功能**：创建日志中间件

**参数**：无

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::middleware::logger;
use axum::Router;

let router = Router::new()
    .layer(logger());
```

#### 2.3.2 `middleware::cors()`

**功能**：创建 CORS 中间件

**参数**：无

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::middleware::cors;
use axum::Router;

let router = Router::new()
    .layer(cors());
```

#### 2.3.3 `middleware::rate_limiter()`

**功能**：创建速率限制中间件

**参数**：
- `limit`：请求限制数量
- `window`：时间窗口（秒）

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::middleware::rate_limiter;
use axum::Router;

let router = Router::new()
    .layer(rate_limiter(100, 60)); // 60秒内最多100个请求
```

#### 2.3.4 `middleware::exception_catcher()`

**功能**：创建异常捕获中间件

**参数**：无

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::middleware::exception_catcher;
use axum::Router;

let router = Router::new()
    .layer(exception_catcher());
```

### 2.4 认证授权

#### 2.4.1 `auth_middleware::jwt_auth()`

**功能**：创建 JWT 认证中间件

**参数**：
- `secret`：JWT 密钥

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::auth_middleware::jwt_auth;
use axum::Router;

let router = Router::new()
    .layer(jwt_auth("your-secret-key"));
```

#### 2.4.2 `auth_middleware::has_permission()`

**功能**：检查用户是否有指定权限

**参数**：
- `permission`：权限名称

**返回值**：`axum::middleware::from_fn` 实例

**示例**：

```rust
use ymaxum::auth_middleware::has_permission;
use axum::Router;

let router = Router::new()
    .layer(has_permission("admin"));
```

### 2.5 数据库操作

#### 2.5.1 `database::get_connection()`

**功能**：获取数据库连接

**参数**：
- `app_state`：应用状态

**返回值**：`Result<sqlx::Pool<sqlx::MySql>, Error>`

**示例**：

```rust
use ymaxum::database::get_connection;

let connection = get_connection(&app_state).await?;
```

#### 2.5.2 `database::execute_query()`

**功能**：执行数据库查询

**参数**：
- `connection`：数据库连接
- `query`：SQL 查询语句
- `params`：查询参数

**返回值**：`Result<sqlx::query::QueryResult, Error>`

**示例**：

```rust
use ymaxum::database::execute_query;

let result = execute_query(
    &connection,
    "INSERT INTO users (name, email) VALUES (?, ?)",
    &[&"John Doe", &"john@example.com"]
).await?;
```

### 2.6 缓存操作

#### 2.6.1 `cache::get()`

**功能**：从缓存中获取数据

**参数**：
- `key`：缓存键

**返回值**：`Option<T>`

**示例**：

```rust
use ymaxum::cache::get;

let value: Option<String> = get("user:1").await;
```

#### 2.6.2 `cache::set()`

**功能**：设置缓存数据

**参数**：
- `key`：缓存键
- `value`：缓存值
- `expiration`：过期时间（秒）

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::cache::set;

set("user:1", "John Doe", 3600).await?; // 1小时过期
```

#### 2.6.3 `cache::delete()`

**功能**：删除缓存数据

**参数**：
- `key`：缓存键

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::cache::delete;

delete("user:1").await?;
```

### 2.7 配置管理

#### 2.7.1 `config::load_config()`

**功能**：加载配置文件

**参数**：
- `path`：配置文件路径

**返回值**：`Result<Config, Error>`

**示例**：

```rust
use ymaxum::config::load_config;

let config = load_config("config/server.toml").await?;
```

#### 2.7.2 `config::get_config()`

**功能**：获取配置值

**参数**：
- `key`：配置键

**返回值**：`Option<T>`

**示例**：

```rust
use ymaxum::config::get_config;

let port: Option<u16> = get_config("server.port").await;
```

### 2.8 日志系统

#### 2.8.1 `log::info()`

**功能**：记录信息级别的日志

**参数**：
- `message`：日志消息

**返回值**：无

**示例**：

```rust
use log::info;

info!("Server started on port 3000");
```

#### 2.8.2 `log::error()`

**功能**：记录错误级别的日志

**参数**：
- `message`：日志消息

**返回值**：无

**示例**：

```rust
use log::error;

error!("Failed to connect to database: {}", error);
```

### 2.9 错误处理

#### 2.9.1 `error::AppError::new()`

**功能**：创建新的应用错误

**参数**：
- `message`：错误消息
- `code`：错误代码

**返回值**：`AppError` 实例

**示例**：

```rust
use ymaxum::error::AppError;

let error = AppError::new("Invalid input", 400);
```

#### 2.9.2 `error::handle_error()`

**功能**：处理应用错误

**参数**：
- `error`：应用错误

**返回值**：`axum::response::Response`

**示例**：

```rust
use ymaxum::error::handle_error;

let response = handle_error(error);
```

## 3. 插件系统 API

### 3.1 插件管理

#### 3.1.1 `plugin::load_plugin()`

**功能**：加载插件

**参数**：
- `path`：插件文件路径

**返回值**：`Result<Box<dyn PluginLifecycle>, Error>`

**示例**：

```rust
use ymaxum::plugin::load_plugin;

let plugin = load_plugin("plugins/customer_service.axpl").await?;
```

#### 3.1.2 `plugin::start_plugin()`

**功能**：启动插件

**参数**：
- `plugin`：插件实例

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::plugin::start_plugin;

start_plugin(&plugin).await?;
```

#### 3.1.3 `plugin::stop_plugin()`

**功能**：停止插件

**参数**：
- `plugin`：插件实例

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::plugin::stop_plugin;

stop_plugin(&plugin).await?;
```

### 3.2 插件生命周期

#### 3.2.1 `PluginLifecycle::init()`

**功能**：初始化插件

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
plugin.init().await?;
```

#### 3.2.2 `PluginLifecycle::start()`

**功能**：启动插件

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
plugin.start().await?;
```

#### 3.2.3 `PluginLifecycle::stop()`

**功能**：停止插件

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
plugin.stop().await?;
```

#### 3.2.4 `PluginLifecycle::uninstall()`

**功能**：卸载插件

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
plugin.uninstall().await?;
```

### 3.3 插件市场

#### 3.3.1 `plugin_market::search_plugins()`

**功能**：搜索插件

**参数**：
- `query`：搜索查询

**返回值**：`Result<Vec<PluginInfo>, Error>`

**示例**：

```rust
use ymaxum::plugin_market::search_plugins;

let plugins = search_plugins("customer service").await?;
```

#### 3.3.2 `plugin_market::download_plugin()`

**功能**：下载插件

**参数**：
- `plugin_id`：插件 ID
- `version`：插件版本

**返回值**：`Result<Vec<u8>, Error>`

**示例**：

```rust
use ymaxum::plugin_market::download_plugin;

let plugin_data = download_plugin("customer_service", "1.0.0").await?;
```

## 4. 场景适配系统 API

### 4.1 场景管理

#### 4.1.1 `scene::activate_scene()`

**功能**：激活场景

**参数**：
- `name`：场景名称

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::scene::activate_scene;

activate_scene("game").await?;
```

#### 4.1.2 `scene::deactivate_scene()`

**功能**：停用场景

**参数**：
- `name`：场景名称

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::scene::deactivate_scene;

deactivate_scene("game").await?;
```

### 4.2 场景适配器

#### 4.2.1 `scene::game::PlayerManager::new()`

**功能**：创建游戏场景的玩家管理器

**参数**：无

**返回值**：`PlayerManager` 实例

**示例**：

```rust
use ymaxum::scene::game::PlayerManager;

let player_manager = PlayerManager::new();
```

#### 4.2.2 `scene::game::PlayerManager::create_player()`

**功能**：创建玩家

**参数**：
- `name`：玩家名称

**返回值**：`Result<Player, Error>`

**示例**：

```rust
let player = player_manager.create_player("John Doe").await?;
```

#### 4.2.3 `scene::mall::OrderManager::new()`

**功能**：创建商城场景的订单管理器

**参数**：无

**返回值**：`OrderManager` 实例

**示例**：

```rust
use ymaxum::scene::mall::OrderManager;

let order_manager = OrderManager::new();
```

#### 4.2.4 `scene::mall::OrderManager::create_order()`

**功能**：创建订单

**参数**：
- `user_id`：用户 ID
- `items`：订单商品
- `total_amount`：订单总金额

**返回值**：`Result<Order, Error>`

**示例**：

```rust
let order = order_manager.create_order(
    "user1",
    vec![("product1", 2, 100)],
    200
).await?;
```

## 5. 安全防护系统 API

### 5.1 认证授权

#### 5.1.1 `security::api_key::generate_api_key()`

**功能**：生成 API 密钥

**参数**：
- `user_id`：用户 ID

**返回值**：`String`

**示例**：

```rust
use ymaxum::security::api_key::generate_api_key;

let api_key = generate_api_key("user1");
```

#### 5.1.2 `security::api_key::validate_api_key()`

**功能**：验证 API 密钥

**参数**：
- `api_key`：API 密钥

**返回值**：`Result<String, Error>`

**示例**：

```rust
use ymaxum::security::api_key::validate_api_key;

let user_id = validate_api_key("your-api-key").await?;
```

### 5.2 数据加密

#### 5.2.1 `security::encrypt::encrypt()`

**功能**：加密数据

**参数**：
- `data`：待加密数据
- `key`：加密密钥

**返回值**：`Result<Vec<u8>, Error>`

**示例**：

```rust
use ymaxum::security::encrypt::encrypt;

let encrypted_data = encrypt("sensitive data", "your-secret-key").await?;
```

#### 5.2.2 `security::encrypt::decrypt()`

**功能**：解密数据

**参数**：
- `encrypted_data`：加密数据
- `key`：加密密钥

**返回值**：`Result<String, Error>`

**示例**：

```rust
use ymaxum::security::encrypt::decrypt;

let decrypted_data = decrypt(&encrypted_data, "your-secret-key").await?;
```

### 5.3 漏洞扫描

#### 5.3.1 `security::scanner::scan()`

**功能**：扫描系统漏洞

**参数**：无

**返回值**：`Result<Vec<Vulnerability>, Error>`

**示例**：

```rust
use ymaxum::security::scanner::scan;

let vulnerabilities = scan().await?;
```

#### 5.3.2 `security::scanner::fix()`

**功能**：修复系统漏洞

**参数**：
- `vulnerability`：漏洞信息

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::security::scanner::fix;

fix(&vulnerability).await?;
```

## 6. 运维管理系统 API

### 6.1 日志管理

#### 6.1.1 `ops::log::get_logs()`

**功能**：获取系统日志

**参数**：
- `start_time`：开始时间
- `end_time`：结束时间
- `level`：日志级别

**返回值**：`Result<Vec<LogEntry>, Error>`

**示例**：

```rust
use ymaxum::ops::log::get_logs;

let logs = get_logs(
    "2026-01-01T00:00:00Z",
    "2026-01-02T00:00:00Z",
    "ERROR"
).await?;
```

#### 6.1.2 `ops::log::clear_logs()`

**功能**：清理系统日志

**参数**：
- `days`：保留天数

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::ops::log::clear_logs;

clear_logs(7).await?; // 保留7天的日志
```

### 6.2 监控告警

#### 6.2.1 `ops::monitor::get_metrics()`

**功能**：获取系统指标

**参数**：无

**返回值**：`Result<Metrics, Error>`

**示例**：

```rust
use ymaxum::ops::monitor::get_metrics;

let metrics = get_metrics().await?;
```

#### 6.2.2 `ops::monitor::set_alert_threshold()`

**功能**：设置告警阈值

**参数**：
- `metric`：指标名称
- `threshold`：告警阈值

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::ops::monitor::set_alert_threshold;

set_alert_threshold("cpu_usage", 80.0).await?;
```

### 6.3 配置管理

#### 6.3.1 `ops::config_hot::reload_config()`

**功能**：热重载配置

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::ops::config_hot::reload_config;

reload_config().await?;
```

#### 6.3.2 `ops::config_validator::validate_config()`

**功能**：验证配置

**参数**：
- `config_path`：配置文件路径

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::ops::config_validator::validate_config;

validate_config("config/server.toml").await?;
```

## 7. 性能优化系统 API

### 7.1 缓存优化

#### 7.1.1 `performance::cache_optimizer::optimize_cache()`

**功能**：优化缓存配置

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::performance::cache_optimizer::optimize_cache;

optimize_cache().await?;
```

#### 7.1.2 `performance::cache_optimizer::get_cache_stats()`

**功能**：获取缓存统计信息

**参数**：无

**返回值**：`Result<CacheStats, Error>`

**示例**：

```rust
use ymaxum::performance::cache_optimizer::get_cache_stats;

let stats = get_cache_stats().await?;
```

### 7.2 数据库优化

#### 7.2.1 `performance::database_optimizer::optimize_queries()`

**功能**：优化数据库查询

**参数**：无

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::performance::database_optimizer::optimize_queries;

optimize_queries().await?;
```

#### 7.2.2 `performance::database_optimizer::get_slow_queries()`

**功能**：获取慢查询

**参数**：
- `threshold`：慢查询阈值（毫秒）

**返回值**：`Result<Vec<SlowQuery>, Error>`

**示例**：

```rust
use ymaxum::performance::database_optimizer::get_slow_queries;

let slow_queries = get_slow_queries(100).await?;
```

### 7.3 并发优化

#### 7.3.1 `performance::concurrency_optimizer::optimize_thread_pool()`

**功能**：优化线程池配置

**参数**：
- `size`：线程池大小

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::performance::concurrency_optimizer::optimize_thread_pool;

optimize_thread_pool(8).await?;
```

#### 7.3.2 `performance::concurrency_optimizer::get_thread_pool_stats()`

**功能**：获取线程池统计信息

**参数**：无

**返回值**：`Result<ThreadPoolStats, Error>`

**示例**：

```rust
use ymaxum::performance::concurrency_optimizer::get_thread_pool_stats;

let stats = get_thread_pool_stats().await?;
```

## 8. 实时通信 API

### 8.1 WebSocket

#### 8.1.1 `realtime::websocket::WebSocketServer::new()`

**功能**：创建 WebSocket 服务器

**参数**：无

**返回值**：`WebSocketServer` 实例

**示例**：

```rust
use ymaxum::realtime::websocket::WebSocketServer;

let server = WebSocketServer::new();
```

#### 8.1.2 `realtime::websocket::WebSocketServer::start()`

**功能**：启动 WebSocket 服务器

**参数**：
- `port`：端口号

**返回值**：`Result<(), Error>`

**示例**：

```rust
server.start(8080).await?;
```

#### 8.1.3 `realtime::websocket::WebSocketServer::send_message()`

**功能**：发送 WebSocket 消息

**参数**：
- `connection_id`：连接 ID
- `message`：消息内容

**返回值**：`Result<(), Error>`

**示例**：

```rust
server.send_message("connection1", "Hello, WebSocket!").await?;
```

### 8.2 消息推送

#### 8.2.1 `realtime::message_push::push_notification()`

**功能**：推送通知

**参数**：
- `user_id`：用户 ID
- `message`：通知消息

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::realtime::message_push::push_notification;

push_notification("user1", "Your order has been shipped").await?;
```

## 9. 区块链集成 API

### 9.1 智能合约

#### 9.1.1 `blockchain::smartcontract::deploy_contract()`

**功能**：部署智能合约

**参数**：
- `contract_code`：合约代码
- `params`：合约参数

**返回值**：`Result<String, Error>`

**示例**：

```rust
use ymaxum::blockchain::smartcontract::deploy_contract;

let contract_address = deploy_contract(
    "contract code here",
    vec!["param1", "param2"]
).await?;
```

#### 9.1.2 `blockchain::smartcontract::call_contract()`

**功能**：调用智能合约

**参数**：
- `contract_address`：合约地址
- `method`：合约方法
- `params`：方法参数

**返回值**：`Result<serde_json::Value, Error>`

**示例**：

```rust
use ymaxum::blockchain::smartcontract::call_contract;

let result = call_contract(
    "0x1234567890123456789012345678901234567890",
    "transfer",
    vec!["0x9876543210987654321098765432109876543210", "100"]
).await?;
```

### 9.2 钱包集成

#### 9.2.1 `blockchain::wallet::connect_wallet()`

**功能**：连接钱包

**参数**：
- `wallet_type`：钱包类型

**返回值**：`Result<String, Error>`

**示例**：

```rust
use ymaxum::blockchain::wallet::connect_wallet;

let wallet_address = connect_wallet("metamask").await?;
```

#### 9.2.2 `blockchain::wallet::get_balance()`

**功能**：获取钱包余额

**参数**：
- `wallet_address`：钱包地址

**返回值**：`Result<f64, Error>`

**示例**：

```rust
use ymaxum::blockchain::wallet::get_balance;

let balance = get_balance("0x1234567890123456789012345678901234567890").await?;
```

## 10. DAPP 开发 API

### 10.1 DAPP 组件

#### 10.1.1 `dapp::components::WalletConnector::new()`

**功能**：创建钱包连接器组件

**参数**：无

**返回值**：`WalletConnector` 实例

**示例**：

```rust
use ymaxum::dapp::components::WalletConnector;

let wallet_connector = WalletConnector::new();
```

#### 10.1.2 `dapp::components::WalletConnector::connect()`

**功能**：连接钱包

**参数**：无

**返回值**：`Result<String, Error>`

**示例**：

```rust
let wallet_address = wallet_connector.connect().await?;
```

#### 10.1.3 `dapp::components::NFTDisplay::new()`

**功能**：创建 NFT 显示组件

**参数**：
- `contract_address`：NFT 合约地址

**返回值**：`NFTDisplay` 实例

**示例**：

```rust
use ymaxum::dapp::components::NFTDisplay;

let nft_display = NFTDisplay::new("0x1234567890123456789012345678901234567890");
```

#### 10.1.4 `dapp::components::NFTDisplay::get_nfts()`

**功能**：获取 NFT

**参数**：
- `wallet_address`：钱包地址

**返回值**：`Result<Vec<NFT>, Error>`

**示例**：

```rust
let nfts = nft_display.get_nfts("0x1234567890123456789012345678901234567890").await?;
```

## 11. GUF 集成 API

### 11.1 GUF 核心

#### 11.1.1 `guf::adapter::GufAdapter::new()`

**功能**：创建 GUF 适配器

**参数**：无

**返回值**：`GufAdapter` 实例

**示例**：

```rust
use ymaxum::guf::adapter::GufAdapter;

let adapter = GufAdapter::new();
```

#### 11.1.2 `guf::adapter::GufAdapter::init()`

**功能**：初始化 GUF 适配器

**参数**：
- `config`：GUF 配置

**返回值**：`Result<(), Error>`

**示例**：

```rust
let config = serde_json::json!({
    "host": "localhost",
    "port": 8080
});

adapter.init(config).await?;
```

### 11.2 GUF 服务

#### 11.2.1 `guf::service::register_service()`

**功能**：注册 GUF 服务

**参数**：
- `service_name`：服务名称
- `service_config`：服务配置

**返回值**：`Result<(), Error>`

**示例**：

```rust
use ymaxum::guf::service::register_service;

let config = serde_json::json!({
    "host": "localhost",
    "port": 8080,
    "protocol": "http"
});

register_service("java_service", config).await?;
```

#### 11.2.2 `guf::service::call_service()`

**功能**：调用 GUF 服务

**参数**：
- `service_name`：服务名称
- `method`：服务方法
- `params`：方法参数

**返回值**：`Result<serde_json::Value, Error>`

**示例**：

```rust
use ymaxum::guf::service::call_service;

let result = call_service(
    "java_service",
    "get_user",
    serde_json::json!({
        "user_id": "user1"
    })
).await?;
```

## 12. 工具 API

### 12.1 代码质量分析

#### 12.1.1 `tools::code_quality_analyzer::analyze()`

**功能**：分析代码质量

**参数**：
- `path`：代码路径

**返回值**：`Result<CodeQualityReport, Error>`

**示例**：

```rust
use ymaxum::tools::code_quality_analyzer::analyze;

let report = analyze("./src").await?;
```

### 12.2 性能分析

#### 12.2.1 `tools::performance_analyzer::analyze()`

**功能**：分析系统性能

**参数**：无

**返回值**：`Result<PerformanceReport, Error>`

**示例**：

```rust
use ymaxum::tools::performance_analyzer::analyze;

let report = analyze().await?;
```

### 12.3 安全扫描

#### 12.3.1 `tools::security_scanner::scan()`

**功能**：扫描系统安全

**参数**：无

**返回值**：`Result<SecurityReport, Error>`

**示例**：

```rust
use ymaxum::tools::security_scanner::scan;

let report = scan().await?;
```

## 13. 错误处理

### 13.1 错误类型

#### 13.1.1 `AppError`

**功能**：应用错误类型

**字段**：
- `message`：错误消息
- `code`：错误代码

**示例**：

```rust
use ymaxum::error::AppError;

let error = AppError::new("Invalid input", 400);
```

#### 13.1.2 `PluginError`

**功能**：插件错误类型

**字段**：
- `message`：错误消息
- `plugin_name`：插件名称

**示例**：

```rust
use ymaxum::plugin::PluginError;

let error = PluginError::new("Plugin initialization failed", "customer_service");
```

### 13.2 错误处理函数

#### 13.2.1 `handle_error()`

**功能**：处理应用错误

**参数**：
- `error`：应用错误

**返回值**：`axum::response::Response`

**示例**：

```rust
use ymaxum::error::handle_error;

let response = handle_error(error);
```

#### 13.2.2 `handle_plugin_error()`

**功能**：处理插件错误

**参数**：
- `error`：插件错误

**返回值**：`axum::response::Response`

**示例**：

```rust
use ymaxum::plugin::handle_plugin_error;

let response = handle_plugin_error(error);
```

## 14. 配置管理

### 14.1 配置结构

#### 14.1.1 `Config`

**功能**：配置结构

**字段**：
- `server`：服务器配置
- `database`：数据库配置
- `redis`：Redis 配置
- `security`：安全配置
- `plugin`：插件配置

**示例**：

```rust
use ymaxum::config::Config;

let config = Config::load("config/server.toml").await?;
```

### 14.2 配置加载

#### 14.2.1 `Config::load()`

**功能**：加载配置

**参数**：
- `path`：配置文件路径

**返回值**：`Result<Config, Error>`

**示例**：

```rust
use ymaxum::config::Config;

let config = Config::load("config/server.toml").await?;
```

#### 14.2.2 `Config::get()`

**功能**：获取配置值

**参数**：
- `key`：配置键

**返回值**：`Option<T>`

**示例**：

```rust
let port: Option<u16> = config.get("server.port");
```

## 15. 总结

YMAxum 框架提供了丰富的 API 接口，涵盖了核心框架、插件系统、场景适配系统、安全防护系统、运维管理系统、性能优化系统、实时通信系统、区块链集成系统、DAPP 开发系统、GUF 集成系统和工具系统等多个方面。这些 API 接口为开发者提供了全面的功能支持，加速应用开发。

本文档详细描述了 YMAxum 框架的 API 接口，包括功能、参数、返回值和示例代码。开发者可以根据本文档了解和使用 YMAxum 框架的 API，加速应用开发。

## 16. 版本历史

| 版本 | 日期 | 变更内容 |
|------|------|----------|
| 1.0.0 | 2026-01-20 | 初始版本，包含所有核心 API |
| 1.1.0 | 2026-01-31 | 添加性能优化系统 API |
| 1.2.0 | 2026-02-04 | 添加 GUF 集成 API |
| 1.3.0 | 2026-02-04 | 添加 DAPP 开发 API |
| 1.4.0 | 2026-02-05 | 添加自动化工具 API |
| 1.5.0 | 2026-02-20 | 添加 Serverless 架构 API |
| 1.6.0 | 2026-02-20 | 添加 AI 辅助开发工具 API |

## 17. 联系方式

如果您在使用 YMAxum 框架的 API 过程中遇到问题，可以通过以下方式联系我们：

- **GitHub Issues**：https://github.com/ymaxum/ymaxum/issues
- **官方文档**：https://docs.ymaxum.com
- **社区论坛**：https://forum.ymaxum.com
- **电子邮件**：support@ymaxum.com

我们会及时回复您的问题，并不断完善 YMAxum 框架的 API 文档。