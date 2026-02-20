# YMAxum 框架代码质量分析报告

## 报告生成日期
2026-02-12 00:45:37

## 检查结果

### 检查名称
代码格式化检查

### 检查时间
2026-02-12 00:45:35

### 检查持续时间
10s

### 检查结果
- **状态**：失败
- **退出码**：1

### 发现的问题

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\core\state.rs:28:

- **文件**：
  **消息**： use crate::ops::fault_handling::FaultHandlingManager;

- **文件**：
  **消息**： use crate::ops::log::LogManager;

- **文件**：
  **消息**： use crate::ops::monitor::MonitorService;

- **文件**：
  **消息**：[31m-use crate::points::PointsModule;

- **文件**：
  **消息**：[0m use crate::plugin::PluginManager;

- **文件**：
  **消息**： use crate::plugin::dependency::DependencyManager;

- **文件**：
  **消息**： use crate::plugin::market::PluginMarketplace;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\core\state.rs:35:

- **文件**：
  **消息**：[32m+use crate::points::PointsModule;

- **文件**：
  **消息**：[0m use crate::referral::ReferralModule;

- **文件**：
  **消息**： use crate::rights::RightsModule;

- **文件**：
  **消息**： use crate::traffic::{CircuitBreaker, LoadBalancer, RateLimiter, TrafficMonitor, TrafficShaping};

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:1:

- **文件**：
  **消息**：[31m-use axum::{Router}; use serde::{Deserialize, Serialize}; use crate::fraud::core::{FraudCore, TransactionType, ArbitrationResult}; use crate::fraud::storage::FraudStorage;

- **文件**：
  **消息**：[0m[32m+use crate::fraud::core::{ArbitrationResult, FraudCore, TransactionType};

- **文件**：
  **消息**：[0m[32m+use crate::fraud::storage::FraudStorage;

- **文件**：
  **消息**：[0m[32m+use axum::Router;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// API璇锋眰鍜屽搷搴旂粨鏋? #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:63:

- **文件**：
  **消息**： }

- **文件**：
  **消息**： 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：[31m-pub struct GetRiskRulesRequest {

- **文件**：
  **消息**：[0m[31m-}

- **文件**：
  **消息**：[0m[32m+pub struct GetRiskRulesRequest {}

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**： pub struct ApiResponse<T> {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:88:

- **文件**：
  **消息**：     pub fn new() -> Self {

- **文件**：
  **消息**：         let core = FraudCore::new();

- **文件**：
  **消息**：         let storage = FraudStorage::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let router = Router::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             core,

- **文件**：
  **消息**：             storage,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:97:

- **文件**：
  **消息**：             router,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:104:

- **文件**：
  **消息**：         self.storage.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇璺敱鍣?     pub fn router(&self) -> &Router {

- **文件**：
  **消息**：         &self.router

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:111:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 璇勪及浜ゆ槗椋庨櫓

- **文件**：
  **消息**：     async fn assess_risk(

- **文件**：
  **消息**：         req: AssessRiskRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:116:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let (transaction, risk_level) = api.core.assess_transaction_risk(

- **文件**：
  **消息**：[0m[31m-            req.from_user_id,

- **文件**：
  **消息**：[0m[31m-            req.to_user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.transaction_type,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (transaction, risk_level) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .assess_transaction_risk(

- **文件**：
  **消息**：[0m[32m+                req.from_user_id,

- **文件**：
  **消息**：[0m[32m+                req.to_user_id,

- **文件**：
  **消息**：[0m[32m+                req.amount,

- **文件**：
  **消息**：[0m[32m+                req.transaction_type,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+                req.business_id,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction_json = serde_json::to_value(transaction)?;

- **文件**：
  **消息**：         let risk_level_json = serde_json::to_value(risk_level)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        api.storage.save_transaction(transaction_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_transaction(transaction_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Risk assessed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:138:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏍囪浜ゆ槗寮傚父

- **文件**：
  **消息**：     async fn mark_abnormal(

- **文件**：
  **消息**：         req: MarkAbnormalRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:145:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let transaction = api.core.mark_transaction_abnormal(req.transaction_id, req.reason).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let transaction = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .mark_transaction_abnormal(req.transaction_id, req.reason)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction_json = serde_json::to_value(transaction)?;

- **文件**：
  **消息**：[31m-        api.storage.save_transaction(transaction_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_transaction(transaction_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Transaction marked as abnormal".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:155:

- **文件**：
  **消息**：             data: Some(transaction_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澶勭悊浜ゆ槗

- **文件**：
  **消息**：     async fn process_transaction(

- **文件**：
  **消息**：         req: ProcessTransactionRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:162:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let transaction = api.core.process_transaction(req.transaction_id, req.approve).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let transaction = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .process_transaction(req.transaction_id, req.approve)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction_json = serde_json::to_value(transaction)?;

- **文件**：
  **消息**：[31m-        api.storage.save_transaction(transaction_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_transaction(transaction_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Transaction processed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:172:

- **文件**：
  **消息**：             data: Some(transaction_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戣捣浠茶

- **文件**：
  **消息**：     async fn initiate_arbitration(

- **文件**：
  **消息**：         req: InitiateArbitrationRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:179:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let arbitration = api.core.initiate_arbitration(

- **文件**：
  **消息**：[0m[31m-            req.transaction_id,

- **文件**：
  **消息**：[0m[31m-            req.initiator_id,

- **文件**：
  **消息**：[0m[31m-            req.reason,

- **文件**：
  **消息**：[0m[31m-            req.evidences,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let arbitration = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .initiate_arbitration(

- **文件**：
  **消息**：[0m[32m+                req.transaction_id,

- **文件**：
  **消息**：[0m[32m+                req.initiator_id,

- **文件**：
  **消息**：[0m[32m+                req.reason,

- **文件**：
  **消息**：[0m[32m+                req.evidences,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitration_json = serde_json::to_value(arbitration)?;

- **文件**：
  **消息**：[31m-        api.storage.save_arbitration(arbitration_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_arbitration(arbitration_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Arbitration initiated successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:194:

- **文件**：
  **消息**：             data: Some(arbitration_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澶勭悊浠茶

- **文件**：
  **消息**：     async fn process_arbitration(

- **文件**：
  **消息**：         req: ProcessArbitrationRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:201:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let arbitration = api.core.process_arbitration(

- **文件**：
  **消息**：[0m[31m-            req.arbitration_id,

- **文件**：
  **消息**：[0m[31m-            req.result,

- **文件**：
  **消息**：[0m[31m-            req.decision_reason,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let arbitration = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .process_arbitration(req.arbitration_id, req.result, req.decision_reason)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitration_json = serde_json::to_value(arbitration)?;

- **文件**：
  **消息**：[31m-        api.storage.save_arbitration(arbitration_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_arbitration(arbitration_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Arbitration processed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:215:

- **文件**：
  **消息**：             data: Some(arbitration_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇浜ゆ槗淇℃伅

- **文件**：
  **消息**：     async fn get_transaction(

- **文件**：
  **消息**：         req: GetTransactionRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:223:

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：         let transaction = api.core.get_transaction(req.transaction_id).await?;

- **文件**：
  **消息**：         let transaction_json = serde_json::to_value(transaction)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Transaction retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:230:

- **文件**：
  **消息**：             data: Some(transaction_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浜ゆ槗鍒楄〃

- **文件**：
  **消息**：     async fn get_user_transactions(

- **文件**：
  **消息**：         req: GetUserTransactionsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:237:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let transactions = api.core.get_user_transactions(req.user_id, req.offset, req.limit).await?;

- **文件**：
  **消息**：[0m[32m+        let transactions = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .get_user_transactions(req.user_id, req.offset, req.limit)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let transactions_json = serde_json::to_value(transactions)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User transactions retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:245:

- **文件**：
  **消息**：             data: Some(transactions_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇浠茶淇℃伅

- **文件**：
  **消息**：     async fn get_arbitration(

- **文件**：
  **消息**：         req: GetArbitrationRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:253:

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：         let arbitration = api.core.get_arbitration(req.arbitration_id).await?;

- **文件**：
  **消息**：         let arbitration_json = serde_json::to_value(arbitration)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Arbitration retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:260:

- **文件**：
  **消息**：             data: Some(arbitration_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浠茶鍒楄〃

- **文件**：
  **消息**：     async fn get_user_arbitrations(

- **文件**：
  **消息**：         req: GetUserArbitrationsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:267:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：[31m-        let arbitrations = api.core.get_user_arbitrations(req.user_id, req.offset, req.limit).await?;

- **文件**：
  **消息**：[0m[32m+        let arbitrations = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .get_user_arbitrations(req.user_id, req.offset, req.limit)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let arbitrations_json = serde_json::to_value(arbitrations)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User arbitrations retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:275:

- **文件**：
  **消息**：             data: Some(arbitrations_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇椋庨櫓瑙勫垯

- **文件**：
  **消息**：     async fn get_risk_rules(

- **文件**：
  **消息**：         _req: GetRiskRulesRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:283:

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：         let rules = api.core.get_risk_rules().await?;

- **文件**：
  **消息**：         let rules_json = serde_json::to_value(rules)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Risk rules retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:290:

- **文件**：
  **消息**：             data: Some(rules_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€娴嬪紓甯镐氦鏄?     async fn detect_abnormal(

- **文件**：
  **消息**：         _req: (),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\api\mod.rs:298:

- **文件**：
  **消息**：         let api = FraudApi::new();

- **文件**：
  **消息**：         let abnormal_transactions = api.core.detect_abnormal_transactions().await?;

- **文件**：
  **消息**：         let abnormal_transactions_json = serde_json::to_value(abnormal_transactions)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Abnormal transactions detected successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::sync::Arc; use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::sync::Arc;

- **文件**：
  **消息**：[0m[32m+use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 浜ゆ槗绫诲瀷

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:187:

- **文件**：
  **消息**：             rule_type: "user_age".to_string(),

- **文件**：
  **消息**：             enabled: true,

- **文件**：
  **消息**：         });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             transactions: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：             arbitrations: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:194:

- **文件**：
  **消息**：             risk_rules: Arc::new(RwLock::new(risk_rules)),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:201:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 璇勪及浜ゆ槗椋庨櫓

- **文件**：
  **消息**：     pub async fn assess_transaction_risk(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:212:

- **文件**：
  **消息**：         business_id: Option<String>,

- **文件**：
  **消息**：     ) -> Result<(Transaction, RiskLevel), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let risk_rules = self.risk_rules.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇勪及椋庨櫓绛夌骇

- **文件**：
  **消息**：         let mut risk_level = RiskLevel::Low;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ュぇ棰濅氦鏄撹鍒?[31m-        if let Some(rule) = risk_rules.iter().find(|r| r.id == "large_amount" && r.enabled) {

- **文件**：
  **消息**：[0m[32m+        if let Some(rule) = risk_rules

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .find(|r| r.id == "large_amount" && r.enabled)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             if amount > rule.threshold {

- **文件**：
  **消息**：                 risk_level = rule.risk_level.clone();

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:224:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ュ揩閫熻繛缁氦鏄撹鍒?         let transactions = self.transactions.read().await;

- **文件**：
  **消息**：         let recent_transactions = transactions

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:233:

- **文件**：
  **消息**：                 time_diff.num_hours() < 1

- **文件**：
  **消息**：             })

- **文件**：
  **消息**：             .count();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        if let Some(rule) = risk_rules.iter().find(|r| r.id == "rapid_transactions" && r.enabled) {

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        if let Some(rule) = risk_rules

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .find(|r| r.id == "rapid_transactions" && r.enabled)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             if recent_transactions as f64 > rule.threshold {

- **文件**：
  **消息**：                 if risk_level < rule.risk_level {

- **文件**：
  **消息**：                     risk_level = rule.risk_level.clone();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:241:

- **文件**：
  **消息**：                 }

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓浜ゆ槗璁板綍

- **文件**：
  **消息**：         let transaction = Transaction {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:257:

- **文件**：
  **消息**：             abnormal_reason: None,

- **文件**：
  **消息**：             arbitration_id: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut transactions_write = self.transactions.write().await;

- **文件**：
  **消息**：         transactions_write.push(transaction.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((transaction, risk_level))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏍囪浜ゆ槗寮傚父

- **文件**：
  **消息**：     pub async fn mark_transaction_abnormal(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:271:

- **文件**：
  **消息**：         reason: String,

- **文件**：
  **消息**：     ) -> Result<Transaction, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut transactions = self.transactions.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction_index = transactions

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|t| t.id == transaction_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:278:

- **文件**：
  **消息**：             .ok_or("Transaction not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction = &mut transactions[transaction_index];

- **文件**：
  **消息**：         transaction.status = TransactionStatus::Abnormal;

- **文件**：
  **消息**：         transaction.abnormal_reason = Some(reason);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:283:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(transaction.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澶勭悊浜ゆ槗

- **文件**：
  **消息**：     pub async fn process_transaction(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:291:

- **文件**：
  **消息**：         approve: bool,

- **文件**：
  **消息**：     ) -> Result<Transaction, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut transactions = self.transactions.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction_index = transactions

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|t| t.id == transaction_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:298:

- **文件**：
  **消息**：             .ok_or("Transaction not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transaction = &mut transactions[transaction_index];

- **文件**：
  **消息**：         if approve {

- **文件**：
  **消息**：             transaction.status = TransactionStatus::Success;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:303:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             transaction.status = TransactionStatus::Failed;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(transaction.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戣捣浠茶

- **文件**：
  **消息**：     pub async fn initiate_arbitration(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:320:

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .find(|t| t.id == transaction_id)

- **文件**：
  **消息**：             .ok_or("Transaction not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓浠茶璁板綍

- **文件**：
  **消息**：         let arbitration = Arbitration {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:336:

- **文件**：
  **消息**：             decided_at: None,

- **文件**：
  **消息**：             decision_reason: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut arbitrations = self.arbitrations.write().await;

- **文件**：
  **消息**：         arbitrations.push(arbitration.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏇存柊浜ゆ槗鐘舵€佷负浠茶涓?         let mut transactions_write = self.transactions.write().await;

- **文件**：
  **消息**：[31m-        if let Some(t) = transactions_write.iter_mut().find(|t| t.id == transaction_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(t) = transactions_write

- **文件**：
  **消息**：[0m[32m+            .iter_mut()

- **文件**：
  **消息**：[0m[32m+            .find(|t| t.id == transaction_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             t.status = TransactionStatus::Arbitrating;

- **文件**：
  **消息**：             t.arbitration_id = Some(arbitration.id.clone());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:349:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(arbitration)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澶勭悊浠茶

- **文件**：
  **消息**：     pub async fn process_arbitration(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:358:

- **文件**：
  **消息**：         decision_reason: String,

- **文件**：
  **消息**：     ) -> Result<Arbitration, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut arbitrations = self.arbitrations.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitration_index = arbitrations

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|a| a.id == arbitration_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:365:

- **文件**：
  **消息**：             .ok_or("Arbitration not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitration = &mut arbitrations[arbitration_index];

- **文件**：
  **消息**：         arbitration.status = ArbitrationStatus::Decided;

- **文件**：
  **消息**：         arbitration.result = Some(result);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:370:

- **文件**：
  **消息**：         arbitration.decided_at = Some(chrono::Utc::now());

- **文件**：
  **消息**：         arbitration.decision_reason = Some(decision_reason);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏇存柊浜ゆ槗鐘舵€?         let mut transactions = self.transactions.write().await;

- **文件**：
  **消息**：         let arbitration_id_clone = arbitration_id.clone();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:376:

- **文件**：
  **消息**：[31m-        if let Some(t) = transactions.iter_mut().find(|t| t.arbitration_id == Some(arbitration_id_clone.clone())) {

- **文件**：
  **消息**：[0m[32m+        if let Some(t) = transactions

- **文件**：
  **消息**：[0m[32m+            .iter_mut()

- **文件**：
  **消息**：[0m[32m+            .find(|t| t.arbitration_id == Some(arbitration_id_clone.clone()))

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             t.status = TransactionStatus::Success;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(arbitration.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇浜ゆ槗淇℃伅

- **文件**：
  **消息**：     pub async fn get_transaction(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:392:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Transaction not found".into())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浜ゆ槗鍒楄〃

- **文件**：
  **消息**：     pub async fn get_user_transactions(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:401:

- **文件**：
  **消息**：         limit: u64,

- **文件**：
  **消息**：     ) -> Result<Vec<Transaction>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let transactions = self.transactions.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_transactions: Vec<Transaction> = transactions

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|t| t.from_user_id == user_id || t.to_user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:408:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：         let end = if end > user_transactions.len() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:415:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_transactions[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇浠茶淇℃伅

- **文件**：
  **消息**：     pub async fn get_arbitration(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:431:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Arbitration not found".into())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浠茶鍒楄〃

- **文件**：
  **消息**：     pub async fn get_user_arbitrations(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:440:

- **文件**：
  **消息**：         limit: u64,

- **文件**：
  **消息**：     ) -> Result<Vec<Arbitration>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let arbitrations = self.arbitrations.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_arbitrations: Vec<Arbitration> = arbitrations

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：[31m-            .filter(|a| a.from_user_id == user_id || a.to_user_id == user_id || a.initiator_id == user_id)

- **文件**：
  **消息**：[0m[32m+            .filter(|a| {

- **文件**：
  **消息**：[0m[32m+                a.from_user_id == user_id || a.to_user_id == user_id || a.initiator_id == user_id

- **文件**：
  **消息**：[0m[32m+            })

- **文件**：
  **消息**：[0m             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：         let end = if end > user_arbitrations.len() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:454:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_arbitrations[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇椋庨櫓瑙勫垯

- **文件**：
  **消息**：[31m-    pub async fn get_risk_rules(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<Vec<RiskRule>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn get_risk_rules(&self) -> Result<Vec<RiskRule>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let risk_rules = self.risk_rules.read().await;

- **文件**：
  **消息**：         Ok(risk_rules.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:468:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊椋庨櫓瑙勫垯

- **文件**：
  **消息**：     pub async fn update_risk_rule(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:472:

- **文件**：
  **消息**：         rule: RiskRule,

- **文件**：
  **消息**：     ) -> Result<RiskRule, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut risk_rules = self.risk_rules.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let rule_index = risk_rules

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|r| r.id == rule.id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:480:

- **文件**：
  **消息**：                 risk_rules.push(rule.clone());

- **文件**：
  **消息**：                 risk_rules.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         risk_rules[rule_index] = rule.clone();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(rule)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€娴嬪紓甯镐氦鏄?     pub async fn detect_abnormal_transactions(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:492:

- **文件**：
  **消息**：     ) -> Result<Vec<Transaction>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let transactions = self.transactions.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€娴嬪紓甯镐氦鏄?         let abnormal_transactions: Vec<Transaction> = transactions

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\core\mod.rs:499:

- **文件**：
  **消息**：             .filter(|t| t.status == TransactionStatus::Pending)

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(abnormal_transactions)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\mod.rs:1:

- **文件**：
  **消息**：[31m-pub mod core; pub mod storage; pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod core;

- **文件**：
  **消息**：[0m[32m+pub mod storage;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 闃叉璇堜繚闅滅郴缁熸ā鍧?[31m-/// 

- **文件**：
  **消息**：[0m[32m+///

- **文件**：
  **消息**：[0m /// 璐熻矗淇濋殰浜ゆ槗瀹夊叏锛岄槻姝㈡璇堣涓猴紝鎻愪緵浠茶鏈哄埗

- **文件**：
  **消息**： /// 鏀寔椋庨櫓璇勪及銆佷氦鏄撶洃鎺с€佸紓甯告娴嬨€佷徊瑁佺鐞嗙瓑鍔熻兘

- **文件**：
  **消息**： #[derive(Debug)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\mod.rs:20:

- **文件**：
  **消息**：             api: api::FraudApi::new(),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖栨ā鍧?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\mod.rs:28:

- **文件**：
  **消息**：         self.api.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏍稿績閫昏緫

- **文件**：
  **消息**：     pub fn core(&self) -> &core::FraudCore {

- **文件**：
  **消息**：         &self.core

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\mod.rs:35:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇瀛樺偍妯″潡

- **文件**：
  **消息**：     pub fn storage(&self) -> &storage::FraudStorage {

- **文件**：
  **消息**：         &self.storage

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\mod.rs:40:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇API妯″潡

- **文件**：
  **消息**：     pub fn api(&self) -> &api::FraudApi {

- **文件**：
  **消息**：         &self.api

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::fs::File; use std::io::{Read}; use std::path::Path;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::fs::File;

- **文件**：
  **消息**：[0m[32m+use std::io::Read;

- **文件**：
  **消息**：[0m[32m+use std::path::Path;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 瀛樺偍閰嶇疆

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:32:

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒涘缓鏁版嵁鐩綍

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:40:

- **文件**：
  **消息**：         if !data_path.exists() {

- **文件**：
  **消息**：             std::fs::create_dir_all(data_path)?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓浜ゆ槗璁板綍瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let transactions_path = data_path.join(&self.config.transactions_file);

- **文件**：
  **消息**：         if !transactions_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:47:

- **文件**：
  **消息**：             let file = File::create(transactions_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓浠茶璁板綍瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let arbitrations_path = data_path.join(&self.config.arbitrations_file);

- **文件**：
  **消息**：         if !arbitrations_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:54:

- **文件**：
  **消息**：             let file = File::create(arbitrations_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓椋庨櫓瑙勫垯瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let risk_rules_path = data_path.join(&self.config.risk_rules_file);

- **文件**：
  **消息**：         if !risk_rules_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:61:

- **文件**：
  **消息**：             let file = File::create(risk_rules_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨浜ゆ槗璁板綍

- **文件**：
  **消息**：[31m-    pub async fn save_transaction(&self, transaction: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_transaction(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        transaction: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let transactions_path = data_path.join(&self.config.transactions_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&transactions_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:76:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut transactions: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let transaction_id = transaction["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = transactions.iter().position(|t| t["id"].as_str().unwrap_or_default() == transaction_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = transactions

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|t| t["id"].as_str().unwrap_or_default() == transaction_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             transactions[index] = transaction;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             transactions.push(transaction);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:86:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&transactions_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &transactions)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:91:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨浠茶璁板綍

- **文件**：
  **消息**：[31m-    pub async fn save_arbitration(&self, arbitration: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_arbitration(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        arbitration: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let arbitrations_path = data_path.join(&self.config.arbitrations_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&arbitrations_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:103:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut arbitrations: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let arbitration_id = arbitration["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = arbitrations.iter().position(|a| a["id"].as_str().unwrap_or_default() == arbitration_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = arbitrations

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|a| a["id"].as_str().unwrap_or_default() == arbitration_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             arbitrations[index] = arbitration;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             arbitrations.push(arbitration);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:113:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&arbitrations_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &arbitrations)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:118:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨椋庨櫓瑙勫垯

- **文件**：
  **消息**：[31m-    pub async fn save_risk_rule(&self, rule: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_risk_rule(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        rule: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let risk_rules_path = data_path.join(&self.config.risk_rules_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&risk_rules_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:130:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut rules: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let rule_id = rule["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = rules.iter().position(|r| r["id"].as_str().unwrap_or_default() == rule_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = rules

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|r| r["id"].as_str().unwrap_or_default() == rule_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             rules[index] = rule;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             rules.push(rule);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:140:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&risk_rules_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &rules)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:145:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇浜ゆ槗璁板綍

- **文件**：
  **消息**：[31m-    pub async fn load_transaction(&self, transaction_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_transaction(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        transaction_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let transactions_path = data_path.join(&self.config.transactions_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&transactions_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:157:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transactions: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘浜ゆ槗

- **文件**：
  **消息**：[31m-        let transaction = transactions.into_iter().find(|t| t["id"].as_str().unwrap_or_default() == transaction_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let transaction = transactions

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|t| t["id"].as_str().unwrap_or_default() == transaction_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(transaction)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛浜ゆ槗璁板綍

- **文件**：
  **消息**：     pub async fn load_user_transactions(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:173:

- **文件**：
  **消息**：     ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let transactions_path = data_path.join(&self.config.transactions_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&transactions_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:180:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let transactions: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑浜ゆ槗

- **文件**：
  **消息**：         let user_transactions: Vec<serde_json::Value> = transactions

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:187:

- **文件**：
  **消息**：             .filter(|t| {

- **文件**：
  **消息**：[31m-                t["from_user_id"].as_str().unwrap_or_default() == user_id || 

- **文件**：
  **消息**：[0m[31m-                t["to_user_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m[32m+                t["from_user_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m[32m+                    || t["to_user_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m             })

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 搴旂敤鍒嗛〉

- **文件**：
  **消息**：         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:198:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_transactions[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇浠茶璁板綍

- **文件**：
  **消息**：[31m-    pub async fn load_arbitration(&self, arbitration_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_arbitration(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        arbitration_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let arbitrations_path = data_path.join(&self.config.arbitrations_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&arbitrations_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:213:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitrations: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘浠茶

- **文件**：
  **消息**：[31m-        let arbitration = arbitrations.into_iter().find(|a| a["id"].as_str().unwrap_or_default() == arbitration_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let arbitration = arbitrations

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|a| a["id"].as_str().unwrap_or_default() == arbitration_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(arbitration)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛浠茶璁板綍

- **文件**：
  **消息**：     pub async fn load_user_arbitrations(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:229:

- **文件**：
  **消息**：     ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let arbitrations_path = data_path.join(&self.config.arbitrations_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&arbitrations_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:236:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let arbitrations: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑浠茶

- **文件**：
  **消息**：         let user_arbitrations: Vec<serde_json::Value> = arbitrations

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:243:

- **文件**：
  **消息**：             .filter(|a| {

- **文件**：
  **消息**：[31m-                a["from_user_id"].as_str().unwrap_or_default() == user_id || 

- **文件**：
  **消息**：[0m[31m-                a["to_user_id"].as_str().unwrap_or_default() == user_id || 

- **文件**：
  **消息**：[0m[31m-                a["initiator_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m[32m+                a["from_user_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m[32m+                    || a["to_user_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m[32m+                    || a["initiator_id"].as_str().unwrap_or_default() == user_id

- **文件**：
  **消息**：[0m             })

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 搴旂敤鍒嗛〉

- **文件**：
  **消息**：         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:255:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_arbitrations[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇椋庨櫓瑙勫垯

- **文件**：
  **消息**：[31m-    pub async fn load_risk_rules(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_risk_rules(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let risk_rules_path = data_path.join(&self.config.risk_rules_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&risk_rules_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:270:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let rules: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(rules)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鎵归噺淇濆瓨浜ゆ槗璁板綍

- **文件**：
  **消息**：     pub async fn batch_save_transactions(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:281:

- **文件**：
  **消息**：     ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let transactions_path = data_path.join(&self.config.transactions_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&transactions_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:288:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut existing_transactions: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍚堝苟浜ゆ槗璁板綍

- **文件**：
  **消息**：         for transaction in transactions {

- **文件**：
  **消息**：             let transaction_id = transaction["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:295:

- **文件**：
  **消息**：[31m-            if let Some(index) = existing_transactions.iter().position(|t| t["id"].as_str().unwrap_or_default() == transaction_id) {

- **文件**：
  **消息**：[0m[32m+            if let Some(index) = existing_transactions

- **文件**：
  **消息**：[0m[32m+                .iter()

- **文件**：
  **消息**：[0m[32m+                .position(|t| t["id"].as_str().unwrap_or_default() == transaction_id)

- **文件**：
  **消息**：[0m[32m+            {

- **文件**：
  **消息**：[0m                 existing_transactions[index] = transaction;

- **文件**：
  **消息**：             } else {

- **文件**：
  **消息**：                 existing_transactions.push(transaction);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:299:

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&transactions_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &existing_transactions)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\fraud\storage\mod.rs:305:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:1:

- **文件**：
  **消息**：[31m-use axum::{Router}; use serde::{Deserialize, Serialize}; use crate::points::core::{PointsCore, PointsType}; use crate::points::storage::PointsStorage;

- **文件**：
  **消息**：[0m[32m+use crate::points::core::{PointsCore, PointsType};

- **文件**：
  **消息**：[0m[32m+use crate::points::storage::PointsStorage;

- **文件**：
  **消息**：[0m[32m+use axum::Router;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// API璇锋眰鍜屽搷搴旂粨鏋? #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:77:

- **文件**：
  **消息**：     pub fn new() -> Self {

- **文件**：
  **消息**：         let core = PointsCore::new();

- **文件**：
  **消息**：         let storage = PointsStorage::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let router = Router::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             core,

- **文件**：
  **消息**：             storage,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:86:

- **文件**：
  **消息**：             router,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:93:

- **文件**：
  **消息**：         self.storage.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇璺敱鍣?     pub fn router(&self) -> &Router {

- **文件**：
  **消息**：         &self.router

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:100:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澧炲姞绉垎

- **文件**：
  **消息**：     async fn add_points(

- **文件**：
  **消息**：         req: AddPointsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:105:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let (balance, record) = api.core.add_points(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.points_type,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (balance, record) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .add_points(

- **文件**：
  **消息**：[0m[32m+                req.user_id,

- **文件**：
  **消息**：[0m[32m+                req.amount,

- **文件**：
  **消息**：[0m[32m+                req.points_type,

- **文件**：
  **消息**：[0m[32m+                req.business_id,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_json = serde_json::to_value(balance)?;

- **文件**：
  **消息**：         let record_json = serde_json::to_value(record)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_balance(balance_json.clone()).await?;

- **文件**：
  **消息**：         api.storage.save_record(record_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Points added successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:127:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 娑堣€楃Н鍒?     async fn consume_points(

- **文件**：
  **消息**：         req: ConsumePointsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:134:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let (balance, record) = api.core.consume_points(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.points_type,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (balance, record) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .consume_points(

- **文件**：
  **消息**：[0m[32m+                req.user_id,

- **文件**：
  **消息**：[0m[32m+                req.amount,

- **文件**：
  **消息**：[0m[32m+                req.points_type,

- **文件**：
  **消息**：[0m[32m+                req.business_id,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_json = serde_json::to_value(balance)?;

- **文件**：
  **消息**：         let record_json = serde_json::to_value(record)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_balance(balance_json.clone()).await?;

- **文件**：
  **消息**：         api.storage.save_record(record_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Points consumed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:156:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 杞绉垎

- **文件**：
  **消息**：     async fn transfer_points(

- **文件**：
  **消息**：         req: TransferPointsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:163:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let (from_balance, to_balance, from_record, to_record) = api.core.transfer_points(

- **文件**：
  **消息**：[0m[31m-            req.from_user_id,

- **文件**：
  **消息**：[0m[31m-            req.to_user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (from_balance, to_balance, from_record, to_record) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .transfer_points(

- **文件**：
  **消息**：[0m[32m+                req.from_user_id,

- **文件**：
  **消息**：[0m[32m+                req.to_user_id,

- **文件**：
  **消息**：[0m[32m+                req.amount,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let from_balance_json = serde_json::to_value(from_balance)?;

- **文件**：
  **消息**：         let to_balance_json = serde_json::to_value(to_balance)?;

- **文件**：
  **消息**：         let from_record_json = serde_json::to_value(from_record)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:175:

- **文件**：
  **消息**：         let to_record_json = serde_json::to_value(to_record)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_balance(from_balance_json.clone()).await?;

- **文件**：
  **消息**：         api.storage.save_balance(to_balance_json.clone()).await?;

- **文件**：
  **消息**：         api.storage.save_record(from_record_json.clone()).await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:180:

- **文件**：
  **消息**：         api.storage.save_record(to_record_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Points transferred successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:190:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛绉垎浣欓

- **文件**：
  **消息**：     async fn get_balance(

- **文件**：
  **消息**：         req: GetBalanceRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:198:

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：         let balance = api.core.get_user_balance(req.user_id).await?;

- **文件**：
  **消息**：         let balance_json = serde_json::to_value(balance)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Balance retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:205:

- **文件**：
  **消息**：             data: Some(balance_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛绉垎璁板綍

- **文件**：
  **消息**：     async fn get_records(

- **文件**：
  **消息**：         req: GetRecordsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:212:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let records = api.core.get_user_points_records(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.offset,

- **文件**：
  **消息**：[0m[31m-            req.limit,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[32m+        let records = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .get_user_points_records(req.user_id, req.offset, req.limit)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let records_json = serde_json::to_value(records)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Records retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:224:

- **文件**：
  **消息**：             data: Some(records_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍐荤粨绉垎

- **文件**：
  **消息**：     async fn freeze_points(

- **文件**：
  **消息**：         req: FreezePointsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:231:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let balance = api.core.freeze_points(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[32m+        let balance = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .freeze_points(req.user_id, req.amount, req.business_id, req.description)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let balance_json = serde_json::to_value(balance)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_balance(balance_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Points frozen successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:246:

- **文件**：
  **消息**：             data: Some(balance_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瑙ｅ喕绉垎

- **文件**：
  **消息**：     async fn unfreeze_points(

- **文件**：
  **消息**：         req: UnfreezePointsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\api\mod.rs:253:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = PointsApi::new();

- **文件**：
  **消息**：[31m-        let balance = api.core.unfreeze_points(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[32m+        let balance = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .unfreeze_points(req.user_id, req.amount, req.business_id, req.description)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let balance_json = serde_json::to_value(balance)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_balance(balance_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Points unfrozen successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::sync::Arc; use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::sync::Arc;

- **文件**：
  **消息**：[0m[32m+use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 绉垎绫诲瀷

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:74:

- **文件**：
  **消息**：             points_records: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:81:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛绉垎浣欓

- **文件**：
  **消息**：     pub async fn get_user_balance(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:87:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<UserPointsBalance, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let user_balances = self.user_balances.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if let Some(balance) = user_balances.iter().find(|b| b.user_id == user_id) {

- **文件**：
  **消息**：             Ok(balance.clone())

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:99:

- **文件**：
  **消息**：                 frozen_points: 0.0,

- **文件**：
  **消息**：                 updated_at: chrono::Utc::now(),

- **文件**：
  **消息**：             };

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             let mut user_balances_write = self.user_balances.write().await;

- **文件**：
  **消息**：             user_balances_write.push(default_balance.clone());

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             Ok(default_balance)

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:109:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澧炲姞绉垎

- **文件**：
  **消息**：     pub async fn add_points(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:119:

- **文件**：
  **消息**：         if amount <= 0.0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut user_balances = self.user_balances.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|b| b.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:136:

- **文件**：
  **消息**：                 });

- **文件**：
  **消息**：                 user_balances.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance = &mut user_balances[balance_index];

- **文件**：
  **消息**：         balance.total_points += amount;

- **文件**：
  **消息**：         balance.available_points += amount;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:143:

- **文件**：
  **消息**：         balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let points_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：             user_id: user_id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:152:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：         points_records.push(points_record.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((balance.clone(), points_record))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 娑堣€楃Н鍒?     pub async fn consume_points(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:171:

- **文件**：
  **消息**：         if amount <= 0.0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut user_balances = self.user_balances.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|b| b.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:180:

- **文件**：
  **消息**：             .ok_or("User not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance = &mut user_balances[balance_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if balance.available_points < amount {

- **文件**：
  **消息**：             return Err("Insufficient available points".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:187:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         balance.total_points -= amount;

- **文件**：
  **消息**：         balance.available_points -= amount;

- **文件**：
  **消息**：         balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:191:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let points_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：             user_id: user_id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:199:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：         points_records.push(points_record.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((balance.clone(), points_record))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 杞绉垎

- **文件**：
  **消息**：     pub async fn transfer_points(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:213:

- **文件**：
  **消息**：         to_user_id: String,

- **文件**：
  **消息**：         amount: f64,

- **文件**：
  **消息**：         _description: String,

- **文件**：
  **消息**：[31m-    ) -> Result<(UserPointsBalance, UserPointsBalance, PointsRecord, PointsRecord), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    ) -> Result<

- **文件**：
  **消息**：[0m[32m+        (

- **文件**：
  **消息**：[0m[32m+            UserPointsBalance,

- **文件**：
  **消息**：[0m[32m+            UserPointsBalance,

- **文件**：
  **消息**：[0m[32m+            PointsRecord,

- **文件**：
  **消息**：[0m[32m+            PointsRecord,

- **文件**：
  **消息**：[0m[32m+        ),

- **文件**：
  **消息**：[0m[32m+        Box<dyn std::error::Error>,

- **文件**：
  **消息**：[0m[32m+    > {

- **文件**：
  **消息**：[0m         if amount <= 0.0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:220:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if from_user_id == to_user_id {

- **文件**：
  **消息**：             return Err("Cannot transfer points to yourself".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:224:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 棣栧厛妫€鏌ヨ浆鍑虹敤鎴锋槸鍚﹀瓨鍦ㄥ苟鑾峰彇浣欓淇℃伅

- **文件**：
  **消息**：         let (from_exists, from_available_points) = {

- **文件**：
  **消息**：             let user_balances = self.user_balances.read().await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:228:

- **文件**：
  **消息**：             match user_balances.iter().find(|b| b.user_id == from_user_id) {

- **文件**：
  **消息**：                 Some(balance) => (true, balance.available_points),

- **文件**：
  **消息**：[31m-                None => (false, 0.0)

- **文件**：
  **消息**：[0m[32m+                None => (false, 0.0),

- **文件**：
  **消息**：[0m             }

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if !from_exists {

- **文件**：
  **消息**：             return Err("From user not found".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:237:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if from_available_points < amount {

- **文件**：
  **消息**：             return Err("Insufficient available points".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:241:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鎵ц杞鎿嶄綔

- **文件**：
  **消息**：         let mut user_balances = self.user_balances.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鎴栧垱寤鸿浆鍑虹敤鎴?         let from_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:248:

- **文件**：
  **消息**：             .position(|b| b.user_id == from_user_id)

- **文件**：
  **消息**：             .unwrap();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鎴栧垱寤鸿浆鍏ョ敤鎴?         let to_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:262:

- **文件**：
  **消息**：                 });

- **文件**：
  **消息**：                 user_balances.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鎵ц杞骞惰幏鍙栨洿鏂板悗鐨勪綑棰?         let (from_balance, to_balance) = if from_index < to_index {

- **文件**：
  **消息**：             let (first_half, second_half) = user_balances.split_at_mut(to_index);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:269:

- **文件**：
  **消息**：             let from_balance = &mut first_half[from_index];

- **文件**：
  **消息**：             let to_balance = &mut second_half[0];

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             from_balance.total_points -= amount;

- **文件**：
  **消息**：             from_balance.available_points -= amount;

- **文件**：
  **消息**：             from_balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:275:

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             to_balance.total_points += amount;

- **文件**：
  **消息**：             to_balance.available_points += amount;

- **文件**：
  **消息**：             to_balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:279:

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             (from_balance.clone(), to_balance.clone())

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             let (first_half, second_half) = user_balances.split_at_mut(from_index);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:283:

- **文件**：
  **消息**：             let to_balance = &mut first_half[to_index];

- **文件**：
  **消息**：             let from_balance = &mut second_half[0];

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             from_balance.total_points -= amount;

- **文件**：
  **消息**：             from_balance.available_points -= amount;

- **文件**：
  **消息**：             from_balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:289:

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             to_balance.total_points += amount;

- **文件**：
  **消息**：             to_balance.available_points += amount;

- **文件**：
  **消息**：             to_balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:293:

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             (from_balance.clone(), to_balance.clone())

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓杞嚭璁板綍

- **文件**：
  **消息**：         let from_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:305:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓杞叆璁板綍

- **文件**：
  **消息**：         let to_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:317:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：         points_records.push(from_record.clone());

- **文件**：
  **消息**：         points_records.push(to_record.clone());

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:324:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((from_balance, to_balance, from_record, to_record))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛绉垎璁板綍

- **文件**：
  **消息**：     pub async fn get_user_points_records(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:333:

- **文件**：
  **消息**：         limit: u64,

- **文件**：
  **消息**：     ) -> Result<Vec<PointsRecord>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let points_records = self.points_records.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let filtered_records: Vec<PointsRecord> = points_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|r| r.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:340:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：         let end = if end > filtered_records.len() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:347:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(filtered_records[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊绉垎璁板綍鐨勪氦鏄撳搱甯?     pub async fn update_record_tx_hash(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:358:

- **文件**：
  **消息**：         tx_hash: String,

- **文件**：
  **消息**：     ) -> Result<PointsRecord, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let record_index = points_records

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|r| r.id == record_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:365:

- **文件**：
  **消息**：             .ok_or("Record not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let record = &mut points_records[record_index];

- **文件**：
  **消息**：         record.tx_hash = Some(tx_hash);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(record.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍐荤粨绉垎

- **文件**：
  **消息**：     pub async fn freeze_points(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:381:

- **文件**：
  **消息**：         if amount <= 0.0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut user_balances = self.user_balances.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|b| b.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:390:

- **文件**：
  **消息**：             .ok_or("User not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance = &mut user_balances[balance_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if balance.available_points < amount {

- **文件**：
  **消息**：             return Err("Insufficient available points".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:397:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         balance.available_points -= amount;

- **文件**：
  **消息**：         balance.frozen_points += amount;

- **文件**：
  **消息**：         balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:401:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鍐荤粨璁板綍

- **文件**：
  **消息**：         let freeze_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:405:

- **文件**：
  **消息**：             user_id: user_id.clone(),

- **文件**：
  **消息**：[31m-            amount: 0.0, // 鍐荤粨涓嶆敼鍙樻€荤Н鍒?[0m[32m+            amount: 0.0,                          // 鍐荤粨涓嶆敼鍙樻€荤Н鍒?[0m             points_type: PointsType::OtherReward, // 浣跨敤鍏朵粬绫诲瀷琛ㄧず鍐荤粨

- **文件**：
  **消息**：             business_id: Some(business_id),

- **文件**：
  **消息**：             description: format!("Freeze: {}", description),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:410:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：         points_records.push(freeze_record);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(balance.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瑙ｅ喕绉垎

- **文件**：
  **消息**：     pub async fn unfreeze_points(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:428:

- **文件**：
  **消息**：         if amount <= 0.0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut user_balances = self.user_balances.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance_index = user_balances

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|b| b.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:437:

- **文件**：
  **消息**：             .ok_or("User not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balance = &mut user_balances[balance_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if balance.frozen_points < amount {

- **文件**：
  **消息**：             return Err("Insufficient frozen points".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:444:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         balance.frozen_points -= amount;

- **文件**：
  **消息**：         balance.available_points += amount;

- **文件**：
  **消息**：         balance.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:448:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓瑙ｅ喕璁板綍

- **文件**：
  **消息**：         let unfreeze_record = PointsRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:452:

- **文件**：
  **消息**：             user_id: user_id.clone(),

- **文件**：
  **消息**：[31m-            amount: 0.0, // 瑙ｅ喕涓嶆敼鍙樻€荤Н鍒?[0m[32m+            amount: 0.0,                          // 瑙ｅ喕涓嶆敼鍙樻€荤Н鍒?[0m             points_type: PointsType::OtherReward, // 浣跨敤鍏朵粬绫诲瀷琛ㄧず瑙ｅ喕

- **文件**：
  **消息**：             business_id: Some(business_id),

- **文件**：
  **消息**：             description: format!("Unfreeze: {}", description),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\core\mod.rs:457:

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut points_records = self.points_records.write().await;

- **文件**：
  **消息**：         points_records.push(unfreeze_record);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(balance.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\mod.rs:1:

- **文件**：
  **消息**：[31m-pub mod core; pub mod storage; pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod core;

- **文件**：
  **消息**：[0m[32m+pub mod storage;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 绉垎鐢熸€佺郴缁熸ā鍧?[31m-/// 

- **文件**：
  **消息**：[0m[32m+///

- **文件**：
  **消息**：[0m /// 璐熻矗绠＄悊鐢ㄦ埛绉垎鐨勮幏鍙栥€佹秷鑰椼€佽浆璁╃瓑鍔熻兘

- **文件**：
  **消息**： /// 鏀寔浠诲姟濂栧姳銆佸垱浣滃鍔便€佷氦鏄撴秷鑰椼€佺Н鍒嗗厬鎹㈢瓑鍦烘櫙

- **文件**：
  **消息**： #[derive(Debug)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\mod.rs:20:

- **文件**：
  **消息**：             api: api::PointsApi::new(),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖栨ā鍧?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\mod.rs:28:

- **文件**：
  **消息**：         self.api.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏍稿績閫昏緫

- **文件**：
  **消息**：     pub fn core(&self) -> &core::PointsCore {

- **文件**：
  **消息**：         &self.core

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\mod.rs:35:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇瀛樺偍妯″潡

- **文件**：
  **消息**：     pub fn storage(&self) -> &storage::PointsStorage {

- **文件**：
  **消息**：         &self.storage

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\mod.rs:40:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇API妯″潡

- **文件**：
  **消息**：     pub fn api(&self) -> &api::PointsApi {

- **文件**：
  **消息**：         &self.api

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::fs::File; use std::io::{Read}; use std::path::Path;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::fs::File;

- **文件**：
  **消息**：[0m[32m+use std::io::Read;

- **文件**：
  **消息**：[0m[32m+use std::path::Path;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 瀛樺偍閰嶇疆

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:29:

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒涘缓鏁版嵁鐩綍

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:37:

- **文件**：
  **消息**：         if !data_path.exists() {

- **文件**：
  **消息**：             std::fs::create_dir_all(data_path)?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鐢ㄦ埛绉垎浣欓瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let balances_path = data_path.join(&self.config.balances_file);

- **文件**：
  **消息**：         if !balances_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:44:

- **文件**：
  **消息**：             let file = File::create(balances_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓绉垎璁板綍瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let records_path = data_path.join(&self.config.records_file);

- **文件**：
  **消息**：         if !records_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:51:

- **文件**：
  **消息**：             let file = File::create(records_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鐢ㄦ埛绉垎浣欓

- **文件**：
  **消息**：[31m-    pub async fn save_balance(&self, balance: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_balance(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        balance: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let balances_path = data_path.join(&self.config.balances_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&balances_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:66:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut balances: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let user_id = balance["user_id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = balances.iter().position(|b| b["user_id"].as_str().unwrap_or_default() == user_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = balances

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|b| b["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             balances[index] = balance;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             balances.push(balance);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:76:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&balances_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &balances)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:81:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨绉垎璁板綍

- **文件**：
  **消息**：[31m-    pub async fn save_record(&self, record: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_record(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        record: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let records_path = data_path.join(&self.config.records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:93:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let record_id = record["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = records.iter().position(|r| r["id"].as_str().unwrap_or_default() == record_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = records

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|r| r["id"].as_str().unwrap_or_default() == record_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             records[index] = record;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             records.push(record);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:103:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&records_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &records)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:108:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛绉垎浣欓

- **文件**：
  **消息**：[31m-    pub async fn load_balance(&self, user_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_balance(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let balances_path = data_path.join(&self.config.balances_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&balances_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:120:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balances: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鐢ㄦ埛浣欓

- **文件**：
  **消息**：[31m-        let balance = balances.into_iter().find(|b| b["user_id"].as_str().unwrap_or_default() == user_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let balance = balances

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|b| b["user_id"].as_str().unwrap_or_default() == user_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(balance)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夌敤鎴风Н鍒嗕綑棰?[31m-    pub async fn load_all_balances(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_balances(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let balances_path = data_path.join(&self.config.balances_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&balances_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:138:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let balances: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(balances)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛绉垎璁板綍

- **文件**：
  **消息**：     pub async fn load_user_records(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:151:

- **文件**：
  **消息**：     ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let records_path = data_path.join(&self.config.records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:158:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑璁板綍

- **文件**：
  **消息**：         let user_records: Vec<serde_json::Value> = records

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:165:

- **文件**：
  **消息**：             .filter(|r| r["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 搴旂敤鍒嗛〉

- **文件**：
  **消息**：         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:173:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_records[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夌Н鍒嗚褰?[31m-    pub async fn load_all_records(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_records(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let records_path = data_path.join(&self.config.records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:188:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(records)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鎵归噺淇濆瓨绉垎璁板綍

- **文件**：
  **消息**：     pub async fn batch_save_records(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:199:

- **文件**：
  **消息**：     ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let records_path = data_path.join(&self.config.records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:206:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut existing_records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍚堝苟璁板綍

- **文件**：
  **消息**：         for record in records {

- **文件**：
  **消息**：             let record_id = record["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:213:

- **文件**：
  **消息**：[31m-            if let Some(index) = existing_records.iter().position(|r| r["id"].as_str().unwrap_or_default() == record_id) {

- **文件**：
  **消息**：[0m[32m+            if let Some(index) = existing_records

- **文件**：
  **消息**：[0m[32m+                .iter()

- **文件**：
  **消息**：[0m[32m+                .position(|r| r["id"].as_str().unwrap_or_default() == record_id)

- **文件**：
  **消息**：[0m[32m+            {

- **文件**：
  **消息**：[0m                 existing_records[index] = record;

- **文件**：
  **消息**：             } else {

- **文件**：
  **消息**：                 existing_records.push(record);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:217:

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&records_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &existing_records)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\points\storage\mod.rs:223:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:1:

- **文件**：
  **消息**：[31m-use axum::{Router}; use serde::{Deserialize, Serialize}; use crate::referral::core::{ReferralCore, RewardType, CampaignStatus}; use crate::referral::storage::ReferralStorage;

- **文件**：
  **消息**：[0m[32m+use crate::referral::core::{CampaignStatus, ReferralCore, RewardType};

- **文件**：
  **消息**：[0m[32m+use crate::referral::storage::ReferralStorage;

- **文件**：
  **消息**：[0m[32m+use axum::Router;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// API璇锋眰鍜屽搷搴旂粨鏋? #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:65:

- **文件**：
  **消息**： }

- **文件**：
  **消息**： 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：[31m-pub struct GetCampaignsRequest {

- **文件**：
  **消息**：[0m[31m-}

- **文件**：
  **消息**：[0m[32m+pub struct GetCampaignsRequest {}

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：[31m-pub struct GetTeamsRequest {

- **文件**：
  **消息**：[0m[31m-}

- **文件**：
  **消息**：[0m[32m+pub struct GetTeamsRequest {}

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**： pub struct ApiResponse<T> {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:94:

- **文件**：
  **消息**：     pub fn new() -> Self {

- **文件**：
  **消息**：         let core = ReferralCore::new();

- **文件**：
  **消息**：         let storage = ReferralStorage::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let router = Router::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             core,

- **文件**：
  **消息**：             storage,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:103:

- **文件**：
  **消息**：             router,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:110:

- **文件**：
  **消息**：         self.storage.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇璺敱鍣?     pub fn router(&self) -> &Router {

- **文件**：
  **消息**：         &self.router

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:117:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鐢熸垚閭€璇风爜

- **文件**：
  **消息**：     async fn generate_invite_code(

- **文件**：
  **消息**：         req: GenerateInviteCodeRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:122:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        let expires_at = req.expires_at.map(|s| {

- **文件**：
  **消息**：[0m[31m-            chrono::DateTime::parse_from_rfc3339(&s)

- **文件**：
  **消息**：[0m[31m-                .map(|dt| dt.with_timezone(&chrono::Utc))

- **文件**：
  **消息**：[0m[31m-        }).transpose()?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[31m-        let invite_code = api.core.generate_invite_code(req.user_id, expires_at).await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        let expires_at = req

- **文件**：
  **消息**：[0m[32m+            .expires_at

- **文件**：
  **消息**：[0m[32m+            .map(|s| {

- **文件**：
  **消息**：[0m[32m+                chrono::DateTime::parse_from_rfc3339(&s).map(|dt| dt.with_timezone(&chrono::Utc))

- **文件**：
  **消息**：[0m[32m+            })

- **文件**：
  **消息**：[0m[32m+            .transpose()?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        let invite_code = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .generate_invite_code(req.user_id, expires_at)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let invite_code_json = serde_json::to_value(invite_code)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        api.storage.save_invite_code(invite_code_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_invite_code(invite_code_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Invite code generated successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:138:

- **文件**：
  **消息**：             data: Some(invite_code_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 浣跨敤閭€璇风爜

- **文件**：
  **消息**：     async fn use_invite_code(

- **文件**：
  **消息**：         req: UseInviteCodeRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:145:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：[31m-        let (invite_code, referral_record) = api.core.use_invite_code(req.code, req.referee_id).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (invite_code, referral_record) =

- **文件**：
  **消息**：[0m[32m+            api.core.use_invite_code(req.code, req.referee_id).await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let invite_code_json = serde_json::to_value(invite_code)?;

- **文件**：
  **消息**：         let referral_record_json = serde_json::to_value(referral_record)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        api.storage.save_invite_code(invite_code_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        api.storage.save_referral_record(referral_record_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_invite_code(invite_code_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_referral_record(referral_record_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Invite code used successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:161:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戞斁鎺ㄥ箍濂栧姳

- **文件**：
  **消息**：     async fn issue_reward(

- **文件**：
  **消息**：         req: IssueRewardRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:168:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：[31m-        let referral_record = api.core.issue_reward(req.referral_id, req.reward_amount, req.reward_type).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let referral_record = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .issue_reward(req.referral_id, req.reward_amount, req.reward_type)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let referral_record_json = serde_json::to_value(referral_record)?;

- **文件**：
  **消息**：[31m-        api.storage.save_referral_record(referral_record_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_referral_record(referral_record_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Reward issued successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:178:

- **文件**：
  **消息**：             data: Some(referral_record_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒涘缓鎺ㄥ箍娲诲姩

- **文件**：
  **消息**：     async fn create_campaign(

- **文件**：
  **消息**：         req: CreateCampaignRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:185:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start_at = chrono::DateTime::parse_from_rfc3339(&req.start_at)

- **文件**：
  **消息**：             .map(|dt| dt.with_timezone(&chrono::Utc))?;

- **文件**：
  **消息**：         let end_at = chrono::DateTime::parse_from_rfc3339(&req.end_at)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:191:

- **文件**：
  **消息**：             .map(|dt| dt.with_timezone(&chrono::Utc))?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        let campaign = api.core.create_campaign(

- **文件**：
  **消息**：[0m[31m-            req.name,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-            start_at,

- **文件**：
  **消息**：[0m[31m-            end_at,

- **文件**：
  **消息**：[0m[31m-            req.reward_type,

- **文件**：
  **消息**：[0m[31m-            req.reward_amount,

- **文件**：
  **消息**：[0m[31m-            req.max_rewards,

- **文件**：
  **消息**：[0m[31m-            req.rules,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        let campaign = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .create_campaign(

- **文件**：
  **消息**：[0m[32m+                req.name,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+                start_at,

- **文件**：
  **消息**：[0m[32m+                end_at,

- **文件**：
  **消息**：[0m[32m+                req.reward_type,

- **文件**：
  **消息**：[0m[32m+                req.reward_amount,

- **文件**：
  **消息**：[0m[32m+                req.max_rewards,

- **文件**：
  **消息**：[0m[32m+                req.rules,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let campaign_json = serde_json::to_value(campaign)?;

- **文件**：
  **消息**：         api.storage.save_campaign(campaign_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Campaign created successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:210:

- **文件**：
  **消息**：             data: Some(campaign_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊娲诲姩鐘舵€?     async fn update_campaign_status(

- **文件**：
  **消息**：         req: UpdateCampaignStatusRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:217:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：[31m-        let campaign = api.core.update_campaign_status(req.campaign_id, req.status).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let campaign = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .update_campaign_status(req.campaign_id, req.status)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let campaign_json = serde_json::to_value(campaign)?;

- **文件**：
  **消息**：         api.storage.save_campaign(campaign_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Campaign status updated successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:227:

- **文件**：
  **消息**：             data: Some(campaign_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒涘缓鍥㈤槦

- **文件**：
  **消息**：     async fn create_team(

- **文件**：
  **消息**：         req: CreateTeamRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:234:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let team = api.core.create_team(req.name, req.leader_id).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let team_json = serde_json::to_value(team)?;

- **文件**：
  **消息**：         api.storage.save_team(team_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Team created successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:244:

- **文件**：
  **消息**：             data: Some(team_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛鐨勯個璇风爜

- **文件**：
  **消息**：     async fn get_user_invite_codes(

- **文件**：
  **消息**：         req: GetUserInviteCodesRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:252:

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let invite_codes = api.core.get_user_invite_codes(req.user_id).await?;

- **文件**：
  **消息**：         let invite_codes_json = serde_json::to_value(invite_codes)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User invite codes retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:259:

- **文件**：
  **消息**：             data: Some(invite_codes_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛鐨勬帹骞胯褰?     async fn get_user_referrals(

- **文件**：
  **消息**：         req: GetUserReferralsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:267:

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let referrals = api.core.get_user_referrals(req.user_id).await?;

- **文件**：
  **消息**：         let referrals_json = serde_json::to_value(referrals)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User referrals retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:274:

- **文件**：
  **消息**：             data: Some(referrals_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浣滀负琚帹骞胯€呯殑璁板綍

- **文件**：
  **消息**：     async fn get_user_referred_by(

- **文件**：
  **消息**：         req: GetUserReferredByRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:282:

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let referred_by = api.core.get_user_referred_by(req.user_id).await?;

- **文件**：
  **消息**：         let referred_by_json = serde_json::to_value(referred_by)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User referred by information retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:289:

- **文件**：
  **消息**：             data: Some(referred_by_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛鎺ㄥ箍缁熻

- **文件**：
  **消息**：     async fn get_user_stats(

- **文件**：
  **消息**：         req: GetUserStatsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:296:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let stats = api.core.get_user_stats(req.user_id).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User stats retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:303:

- **文件**：
  **消息**：             data: Some(stats),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夋帹骞挎椿鍔?     async fn get_campaigns(

- **文件**：
  **消息**：         _req: GetCampaignsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:311:

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let campaigns = api.core.get_campaigns().await?;

- **文件**：
  **消息**：         let campaigns_json = serde_json::to_value(campaigns)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Campaigns retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:318:

- **文件**：
  **消息**：             data: Some(campaigns_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夊洟闃?     async fn get_teams(

- **文件**：
  **消息**：         _req: GetTeamsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:326:

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         let teams = api.core.get_teams().await?;

- **文件**：
  **消息**：         let teams_json = serde_json::to_value(teams)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Teams retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:333:

- **文件**：
  **消息**：             data: Some(teams_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€鏌ュ拰鏇存柊娲诲姩鐘舵€?     async fn check_campaigns(

- **文件**：
  **消息**：         _req: (),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\api\mod.rs:340:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = ReferralApi::new();

- **文件**：
  **消息**：         api.core.check_and_update_campaigns().await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Campaigns checked and updated successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::sync::Arc; use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::sync::Arc;

- **文件**：
  **消息**：[0m[32m+use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 鎺ㄥ箍娲诲姩鐘舵€? #[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:137:

- **文件**：
  **消息**：             teams: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:144:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鐢熸垚閭€璇风爜

- **文件**：
  **消息**：     pub async fn generate_invite_code(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:151:

- **文件**：
  **消息**：         expires_at: Option<chrono::DateTime<chrono::Utc>>,

- **文件**：
  **消息**：     ) -> Result<InviteCode, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鐢熸垚鍞竴閭€璇风爜

- **文件**：
  **消息**：[31m-        let code = format!("{}{}", 

- **文件**：
  **消息**：[0m[32m+        let code = format!(

- **文件**：
  **消息**：[0m[32m+            "{}{}",

- **文件**：
  **消息**：[0m             user_id.chars().take(4).collect::<String>().to_uppercase(),

- **文件**：
  **消息**：[31m-            uuid::Uuid::new_v4().to_string().chars().take(8).collect::<String>().to_uppercase()

- **文件**：
  **消息**：[0m[32m+            uuid::Uuid::new_v4()

- **文件**：
  **消息**：[0m[32m+                .to_string()

- **文件**：
  **消息**：[0m[32m+                .chars()

- **文件**：
  **消息**：[0m[32m+                .take(8)

- **文件**：
  **消息**：[0m[32m+                .collect::<String>()

- **文件**：
  **消息**：[0m[32m+                .to_uppercase()

- **文件**：
  **消息**：[0m         );

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let invite_code = InviteCode {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：             code,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:166:

- **文件**：
  **消息**：             used_by: None,

- **文件**：
  **消息**：             used_at: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut invite_codes = self.invite_codes.write().await;

- **文件**：
  **消息**：         invite_codes.push(invite_code.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(invite_code)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 浣跨敤閭€璇风爜

- **文件**：
  **消息**：     pub async fn use_invite_code(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:180:

- **文件**：
  **消息**：         referee_id: String,

- **文件**：
  **消息**：     ) -> Result<(InviteCode, ReferralRecord), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut invite_codes = self.invite_codes.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘閭€璇风爜

- **文件**：
  **消息**：         let code_index = invite_codes

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:187:

- **文件**：
  **消息**：             .position(|c| c.code == code)

- **文件**：
  **消息**：             .ok_or("Invite code not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let invite_code = &mut invite_codes[code_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ラ個璇风爜鏄惁宸蹭娇鐢?         if invite_code.used {

- **文件**：
  **消息**：             return Err("Invite code already used".into());

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:195:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ラ個璇风爜鏄惁杩囨湡

- **文件**：
  **消息**：         if let Some(expires_at) = invite_code.expires_at {

- **文件**：
  **消息**：             if expires_at < chrono::Utc::now() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:200:

- **文件**：
  **消息**：                 return Err("Invite code expired".into());

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏍囪閭€璇风爜涓哄凡浣跨敤

- **文件**：
  **消息**：         invite_code.used = true;

- **文件**：
  **消息**：         invite_code.used_by = Some(referee_id.clone());

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:207:

- **文件**：
  **消息**：         invite_code.used_at = Some(chrono::Utc::now());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鎺ㄥ箍璁板綍

- **文件**：
  **消息**：         let referral_record = ReferralRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:218:

- **文件**：
  **消息**：             campaign_id: None,

- **文件**：
  **消息**：             invite_code: code,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut referral_records = self.referral_records.write().await;

- **文件**：
  **消息**：         referral_records.push(referral_record.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((invite_code.clone(), referral_record))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戞斁鎺ㄥ箍濂栧姳

- **文件**：
  **消息**：     pub async fn issue_reward(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:233:

- **文件**：
  **消息**：         reward_type: RewardType,

- **文件**：
  **消息**：     ) -> Result<ReferralRecord, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut referral_records = self.referral_records.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let record_index = referral_records

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|r| r.id == referral_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:240:

- **文件**：
  **消息**：             .ok_or("Referral record not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let record = &mut referral_records[record_index];

- **文件**：
  **消息**：         record.reward_status = true;

- **文件**：
  **消息**：         record.reward_amount = reward_amount;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:245:

- **文件**：
  **消息**：         record.reward_type = reward_type;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(record.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒涘缓鎺ㄥ箍娲诲姩

- **文件**：
  **消息**：     pub async fn create_campaign(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:271:

- **文件**：
  **消息**：             max_rewards,

- **文件**：
  **消息**：             rules,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut campaigns = self.campaigns.write().await;

- **文件**：
  **消息**：         campaigns.push(campaign.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(campaign)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊娲诲姩鐘舵€?     pub async fn update_campaign_status(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:285:

- **文件**：
  **消息**：         status: CampaignStatus,

- **文件**：
  **消息**：     ) -> Result<ReferralCampaign, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut campaigns = self.campaigns.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let campaign_index = campaigns

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|c| c.id == campaign_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:292:

- **文件**：
  **消息**：             .ok_or("Campaign not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let campaign = &mut campaigns[campaign_index];

- **文件**：
  **消息**：         campaign.status = status;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(campaign.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒涘缓鍥㈤槦

- **文件**：
  **消息**：     pub async fn create_team(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:312:

- **文件**：
  **消息**：             total_rewards: 0.0,

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut teams = self.teams.write().await;

- **文件**：
  **消息**：         teams.push(team.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(team)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛鐨勯個璇风爜

- **文件**：
  **消息**：     pub async fn get_user_invite_codes(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:325:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<Vec<InviteCode>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let invite_codes = self.invite_codes.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_codes: Vec<InviteCode> = invite_codes

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|c| c.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:332:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_codes)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛鐨勬帹骞胯褰?     pub async fn get_user_referrals(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:341:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<Vec<ReferralRecord>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let referral_records = self.referral_records.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_records: Vec<ReferralRecord> = referral_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|r| r.referrer_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:348:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_records)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛浣滀负琚帹骞胯€呯殑璁板綍

- **文件**：
  **消息**：     pub async fn get_user_referred_by(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:357:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<Option<ReferralRecord>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let referral_records = self.referral_records.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let record = referral_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .find(|r| r.referee_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:364:

- **文件**：
  **消息**：             .cloned();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(record)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夋帹骞挎椿鍔?[31m-    pub async fn get_campaigns(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<Vec<ReferralCampaign>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn get_campaigns(&self) -> Result<Vec<ReferralCampaign>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let campaigns = self.campaigns.read().await;

- **文件**：
  **消息**：         Ok(campaigns.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:376:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夊洟闃?[31m-    pub async fn get_teams(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<Vec<TeamInfo>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn get_teams(&self) -> Result<Vec<TeamInfo>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let teams = self.teams.read().await;

- **文件**：
  **消息**：         Ok(teams.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:384:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鍥㈤槦璇︽儏

- **文件**：
  **消息**：[31m-    pub async fn get_team(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-        team_id: String,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<TeamInfo, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn get_team(&self, team_id: String) -> Result<TeamInfo, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let teams = self.teams.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         teams

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .find(|t| t.id == team_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:395:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Team not found".into())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 缁熻鐢ㄦ埛鎺ㄥ箍鏁版嵁

- **文件**：
  **消息**：     pub async fn get_user_stats(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:402:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<serde_json::Value, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let referral_records = self.referral_records.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_records: Vec<ReferralRecord> = referral_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|r| r.referrer_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:409:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let total_referrals = user_records.len() as u32;

- **文件**：
  **消息**：         let total_rewards = user_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:415:

- **文件**：
  **消息**：             .filter(|r| r.reward_status)

- **文件**：
  **消息**：             .map(|r| r.reward_amount)

- **文件**：
  **消息**：             .sum::<f64>();

- **文件**：
  **消息**：[31m-        let pending_rewards = user_records

- **文件**：
  **消息**：[0m[31m-            .iter()

- **文件**：
  **消息**：[0m[31m-            .filter(|r| !r.reward_status)

- **文件**：
  **消息**：[0m[31m-            .count() as u32;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let pending_rewards = user_records.iter().filter(|r| !r.reward_status).count() as u32;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let stats = serde_json::json!({

- **文件**：
  **消息**：             "user_id": user_id,

- **文件**：
  **消息**：             "total_referrals": total_referrals,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:430:

- **文件**：
  **消息**：                 .map(|r| r.created_at.to_string())

- **文件**：
  **消息**：                 .unwrap_or_else(|| "None".to_string()),

- **文件**：
  **消息**：         });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(stats)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€娴嬪拰鏇存柊娲诲姩鐘舵€?[31m-    pub async fn check_and_update_campaigns(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn check_and_update_campaigns(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let mut campaigns = self.campaigns.write().await;

- **文件**：
  **消息**：         let now = chrono::Utc::now();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         for campaign in campaigns.iter_mut() {

- **文件**：
  **消息**：             if campaign.status == CampaignStatus::Pending && campaign.start_at <= now {

- **文件**：
  **消息**：                 campaign.status = CampaignStatus::Active;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\core\mod.rs:448:

- **文件**：
  **消息**：                 campaign.status = CampaignStatus::Ended;

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\mod.rs:1:

- **文件**：
  **消息**：[31m-pub mod core; pub mod storage; pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod core;

- **文件**：
  **消息**：[0m[32m+pub mod storage;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 鎺ㄥ箍寮曟祦鍜屽埡婵€瑁傚彉绯荤粺妯″潡

- **文件**：
  **消息**：[31m-/// 

- **文件**：
  **消息**：[0m[32m+///

- **文件**：
  **消息**：[0m /// 璐熻矗淇冭繘鐢ㄦ埛澧為暱锛岄€氳繃鎺ㄥ箍鍜岃鍙樻満鍒跺惛寮曟柊鐢ㄦ埛

- **文件**：
  **消息**： /// 鏀寔閭€璇风爜鐢熸垚銆佹帹骞垮鍔便€佽鍙樿拷韪€佸洟闃熺鐞嗙瓑鍔熻兘

- **文件**：
  **消息**： #[derive(Debug)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\mod.rs:20:

- **文件**：
  **消息**：             api: api::ReferralApi::new(),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖栨ā鍧?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\mod.rs:28:

- **文件**：
  **消息**：         self.api.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏍稿績閫昏緫

- **文件**：
  **消息**：     pub fn core(&self) -> &core::ReferralCore {

- **文件**：
  **消息**：         &self.core

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\mod.rs:35:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇瀛樺偍妯″潡

- **文件**：
  **消息**：     pub fn storage(&self) -> &storage::ReferralStorage {

- **文件**：
  **消息**：         &self.storage

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\mod.rs:40:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇API妯″潡

- **文件**：
  **消息**：     pub fn api(&self) -> &api::ReferralApi {

- **文件**：
  **消息**：         &self.api

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::fs::File; use std::io::Read; use std::path::Path;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::fs::File;

- **文件**：
  **消息**：[0m[32m+use std::io::Read;

- **文件**：
  **消息**：[0m[32m+use std::path::Path;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 瀛樺偍閰嶇疆

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:35:

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒涘缓鏁版嵁鐩綍

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:43:

- **文件**：
  **消息**：         if !data_path.exists() {

- **文件**：
  **消息**：             std::fs::create_dir_all(data_path)?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓閭€璇风爜瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let invite_codes_path = data_path.join(&self.config.invite_codes_file);

- **文件**：
  **消息**：         if !invite_codes_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:50:

- **文件**：
  **消息**：             let file = File::create(invite_codes_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鎺ㄥ箍璁板綍瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let referral_records_path = data_path.join(&self.config.referral_records_file);

- **文件**：
  **消息**：         if !referral_records_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:57:

- **文件**：
  **消息**：             let file = File::create(referral_records_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鎺ㄥ箍娲诲姩瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let campaigns_path = data_path.join(&self.config.campaigns_file);

- **文件**：
  **消息**：         if !campaigns_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:64:

- **文件**：
  **消息**：             let file = File::create(campaigns_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鍥㈤槦淇℃伅瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let teams_path = data_path.join(&self.config.teams_file);

- **文件**：
  **消息**：         if !teams_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:71:

- **文件**：
  **消息**：             let file = File::create(teams_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨閭€璇风爜

- **文件**：
  **消息**：[31m-    pub async fn save_invite_code(&self, invite_code: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_invite_code(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        invite_code: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let invite_codes_path = data_path.join(&self.config.invite_codes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&invite_codes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:86:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut invite_codes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let code_id = invite_code["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = invite_codes.iter().position(|c| c["id"].as_str().unwrap_or_default() == code_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = invite_codes

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|c| c["id"].as_str().unwrap_or_default() == code_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             invite_codes[index] = invite_code;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             invite_codes.push(invite_code);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:96:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&invite_codes_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &invite_codes)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:101:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鎺ㄥ箍璁板綍

- **文件**：
  **消息**：[31m-    pub async fn save_referral_record(&self, record: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_referral_record(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        record: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let referral_records_path = data_path.join(&self.config.referral_records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&referral_records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:113:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let record_id = record["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = records.iter().position(|r| r["id"].as_str().unwrap_or_default() == record_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = records

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|r| r["id"].as_str().unwrap_or_default() == record_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             records[index] = record;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             records.push(record);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:123:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&referral_records_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &records)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:128:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鎺ㄥ箍娲诲姩

- **文件**：
  **消息**：[31m-    pub async fn save_campaign(&self, campaign: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_campaign(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        campaign: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let campaigns_path = data_path.join(&self.config.campaigns_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&campaigns_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:140:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut campaigns: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let campaign_id = campaign["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = campaigns.iter().position(|c| c["id"].as_str().unwrap_or_default() == campaign_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = campaigns

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|c| c["id"].as_str().unwrap_or_default() == campaign_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             campaigns[index] = campaign;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             campaigns.push(campaign);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:150:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&campaigns_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &campaigns)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:155:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鍥㈤槦淇℃伅

- **文件**：
  **消息**：[31m-    pub async fn save_team(&self, team: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_team(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        team: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let teams_path = data_path.join(&self.config.teams_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&teams_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:167:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut teams: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let team_id = team["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = teams.iter().position(|t| t["id"].as_str().unwrap_or_default() == team_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = teams

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|t| t["id"].as_str().unwrap_or_default() == team_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             teams[index] = team;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             teams.push(team);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:177:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&teams_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &teams)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:182:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇閭€璇风爜

- **文件**：
  **消息**：[31m-    pub async fn load_invite_code(&self, code: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_invite_code(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        code: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let invite_codes_path = data_path.join(&self.config.invite_codes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&invite_codes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:194:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let invite_codes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘閭€璇风爜

- **文件**：
  **消息**：[31m-        let invite_code = invite_codes.into_iter().find(|c| c["code"].as_str().unwrap_or_default() == code);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let invite_code = invite_codes

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|c| c["code"].as_str().unwrap_or_default() == code);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(invite_code)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛鐨勯個璇风爜

- **文件**：
  **消息**：[31m-    pub async fn load_user_invite_codes(&self, user_id: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_user_invite_codes(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let invite_codes_path = data_path.join(&self.config.invite_codes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&invite_codes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:212:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let invite_codes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑閭€璇风爜

- **文件**：
  **消息**：         let user_codes: Vec<serde_json::Value> = invite_codes

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:219:

- **文件**：
  **消息**：             .filter(|c| c["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_codes)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛鐨勬帹骞胯褰?[31m-    pub async fn load_user_referrals(&self, user_id: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_user_referrals(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let referral_records_path = data_path.join(&self.config.referral_records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&referral_records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:233:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑鎺ㄥ箍璁板綍

- **文件**：
  **消息**：         let user_records: Vec<serde_json::Value> = records

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:240:

- **文件**：
  **消息**：             .filter(|r| r["referrer_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_records)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛浣滀负琚帹骞胯€呯殑璁板綍

- **文件**：
  **消息**：[31m-    pub async fn load_user_referred_by(&self, user_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_user_referred_by(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let referral_records_path = data_path.join(&self.config.referral_records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&referral_records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:254:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鐢ㄦ埛浣滀负琚帹骞胯€呯殑璁板綍

- **文件**：
  **消息**：         let record = records

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:261:

- **文件**：
  **消息**：             .find(|r| r["referee_id"].as_str().unwrap_or_default() == user_id);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(record)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夋帹骞挎椿鍔?[31m-    pub async fn load_campaigns(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_campaigns(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let campaigns_path = data_path.join(&self.config.campaigns_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&campaigns_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:274:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let campaigns: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(campaigns)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夊洟闃?     pub async fn load_teams(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:284:

- **文件**：
  **消息**：         let teams_path = data_path.join(&self.config.teams_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&teams_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:289:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let teams: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(teams)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鎵归噺淇濆瓨閭€璇风爜

- **文件**：
  **消息**：     pub async fn batch_save_invite_codes(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:300:

- **文件**：
  **消息**：     ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let invite_codes_path = data_path.join(&self.config.invite_codes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&invite_codes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:307:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut existing_codes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍚堝苟閭€璇风爜

- **文件**：
  **消息**：         for code in invite_codes {

- **文件**：
  **消息**：             let code_id = code["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:314:

- **文件**：
  **消息**：[31m-            if let Some(index) = existing_codes.iter().position(|c| c["id"].as_str().unwrap_or_default() == code_id) {

- **文件**：
  **消息**：[0m[32m+            if let Some(index) = existing_codes

- **文件**：
  **消息**：[0m[32m+                .iter()

- **文件**：
  **消息**：[0m[32m+                .position(|c| c["id"].as_str().unwrap_or_default() == code_id)

- **文件**：
  **消息**：[0m[32m+            {

- **文件**：
  **消息**：[0m                 existing_codes[index] = code;

- **文件**：
  **消息**：             } else {

- **文件**：
  **消息**：                 existing_codes.push(code);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:318:

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&invite_codes_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &existing_codes)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\referral\storage\mod.rs:324:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:1:

- **文件**：
  **消息**：[31m-use axum::{Router, Json, response::IntoResponse}; use serde::{Deserialize, Serialize}; use crate::rights::core::RightsCore; use crate::rights::blockchain::BlockchainClient; use crate::rights::storage::RightsStorage;

- **文件**：
  **消息**：[0m[32m+use crate::rights::blockchain::BlockchainClient;

- **文件**：
  **消息**：[0m[32m+use crate::rights::core::RightsCore;

- **文件**：
  **消息**：[0m[32m+use crate::rights::storage::RightsStorage;

- **文件**：
  **消息**：[0m[32m+use axum::{Json, Router, response::IntoResponse};

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// API璇锋眰鍜屽搷搴旂粨鏋? #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:73:

- **文件**：
  **消息**：         let core = RightsCore::new();

- **文件**：
  **消息**：         let blockchain = BlockchainClient::new();

- **文件**：
  **消息**：         let storage = RightsStorage::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let router = Router::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             core,

- **文件**：
  **消息**：             blockchain,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:83:

- **文件**：
  **消息**：             router,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:91:

- **文件**：
  **消息**：         self.storage.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇璺敱鍣?     pub fn router(&self) -> &Router {

- **文件**：
  **消息**：         &self.router

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:98:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戝竷鎴愭灉

- **文件**：
  **消息**：[31m-    async fn publish_work(

- **文件**：
  **消息**：[0m[31m-        Json(req): Json<PublishWorkRequest>,

- **文件**：
  **消息**：[0m[31m-    ) -> impl IntoResponse {

- **文件**：
  **消息**：[0m[32m+    async fn publish_work(Json(req): Json<PublishWorkRequest>) -> impl IntoResponse {

- **文件**：
  **消息**：[0m         let api = RightsApi::new();

- **文件**：
  **消息**：[31m-        match api.core.publish_work(

- **文件**：
  **消息**：[0m[31m-            req.creator_id,

- **文件**：
  **消息**：[0m[31m-            req.creator_name,

- **文件**：
  **消息**：[0m[31m-            req.title,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await {

- **文件**：
  **消息**：[0m[32m+        match api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .publish_work(req.creator_id, req.creator_name, req.title, req.description)

- **文件**：
  **消息**：[0m[32m+            .await

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             Ok(work) => {

- **文件**：
  **消息**：                 let work_json = serde_json::to_value(work).unwrap();

- **文件**：
  **消息**：                 let _ = api.storage.save_work(work_json.clone()).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:114:

- **文件**：
  **消息**：[31m-                

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m                 Json(ApiResponse {

- **文件**：
  **消息**：                     success: true,

- **文件**：
  **消息**：                     message: "Work published successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:118:

- **文件**：
  **消息**：                     data: Some(work_json),

- **文件**：
  **消息**：                 })

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：[31m-            Err(e) => {

- **文件**：
  **消息**：[0m[31m-                Json(ApiResponse {

- **文件**：
  **消息**：[0m[31m-                    success: false,

- **文件**：
  **消息**：[0m[31m-                    message: format!("Failed to publish work: {}", e),

- **文件**：
  **消息**：[0m[31m-                    data: None,

- **文件**：
  **消息**：[0m[31m-                })

- **文件**：
  **消息**：[0m[31m-            }

- **文件**：
  **消息**：[0m[32m+            Err(e) => Json(ApiResponse {

- **文件**：
  **消息**：[0m[32m+                success: false,

- **文件**：
  **消息**：[0m[32m+                message: format!("Failed to publish work: {}", e),

- **文件**：
  **消息**：[0m[32m+                data: None,

- **文件**：
  **消息**：[0m[32m+            }),

- **文件**：
  **消息**：[0m         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鐢宠纭潈

- **文件**：
  **消息**：     async fn apply_rights(

- **文件**：
  **消息**：         req: ApplyRightsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:134:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = RightsApi::new();

- **文件**：
  **消息**：         let work = api.core.apply_rights(req.work_id.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 瀛樿瘉鍒板尯鍧楅摼

- **文件**：
  **消息**：         let deposit_request = crate::rights::blockchain::DepositRequest {

- **文件**：
  **消息**：             creator_id: work.creator_id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:144:

- **文件**：
  **消息**：             work_description: work.description.clone(),

- **文件**：
  **消息**：             created_at: work.created_at.to_string(),

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let deposit_response = api.blockchain.deposit_work(deposit_request).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏇存柊瀛樿瘉淇℃伅

- **文件**：
  **消息**：[31m-        let updated_work = api.core.update_deposit_info(

- **文件**：
  **消息**：[0m[31m-            work.id.clone(),

- **文件**：
  **消息**：[0m[31m-            deposit_response.tx_hash,

- **文件**：
  **消息**：[0m[31m-            deposit_response.block_height,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let updated_work = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .update_deposit_info(

- **文件**：
  **消息**：[0m[32m+                work.id.clone(),

- **文件**：
  **消息**：[0m[32m+                deposit_response.tx_hash,

- **文件**：
  **消息**：[0m[32m+                deposit_response.block_height,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_json = serde_json::to_value(updated_work)?;

- **文件**：
  **消息**：         api.storage.save_work(work_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Rights applied successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:163:

- **文件**：
  **消息**：             data: Some(work_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙樻洿鏉冨睘

- **文件**：
  **消息**：     async fn change_ownership(

- **文件**：
  **消息**：         req: ChangeOwnershipRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:170:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = RightsApi::new();

- **文件**：
  **消息**：[31m-        let (work, ownership_change) = api.core.change_ownership(

- **文件**：
  **消息**：[0m[31m-            req.work_id.clone(),

- **文件**：
  **消息**：[0m[31m-            req.from_holder_id,

- **文件**：
  **消息**：[0m[31m-            req.from_holder_name,

- **文件**：
  **消息**：[0m[31m-            req.to_holder_id,

- **文件**：
  **消息**：[0m[31m-            req.to_holder_name,

- **文件**：
  **消息**：[0m[31m-            req.reason,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (work, ownership_change) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .change_ownership(

- **文件**：
  **消息**：[0m[32m+                req.work_id.clone(),

- **文件**：
  **消息**：[0m[32m+                req.from_holder_id,

- **文件**：
  **消息**：[0m[32m+                req.from_holder_name,

- **文件**：
  **消息**：[0m[32m+                req.to_holder_id,

- **文件**：
  **消息**：[0m[32m+                req.to_holder_name,

- **文件**：
  **消息**：[0m[32m+                req.reason,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 瀛樿瘉鍒板尯鍧楅摼

- **文件**：
  **消息**：         let ownership_change_request = crate::rights::blockchain::OwnershipChangeRequest {

- **文件**：
  **消息**：             work_id: work.id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:188:

- **文件**：
  **消息**：             changed_at: ownership_change.changed_at.to_string(),

- **文件**：
  **消息**：             reason: ownership_change.reason.clone(),

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[31m-        let deposit_response = api.blockchain.deposit_ownership_change(ownership_change_request).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m[32m+        let deposit_response = api

- **文件**：
  **消息**：[0m[32m+            .blockchain

- **文件**：
  **消息**：[0m[32m+            .deposit_ownership_change(ownership_change_request)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏇存柊瀛樿瘉淇℃伅

- **文件**：
  **消息**：[31m-        let updated_ownership_change = api.core.update_ownership_deposit_info(

- **文件**：
  **消息**：[0m[31m-            ownership_change.id.clone(),

- **文件**：
  **消息**：[0m[31m-            deposit_response.tx_hash,

- **文件**：
  **消息**：[0m[31m-            deposit_response.block_height,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let updated_ownership_change = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .update_ownership_deposit_info(

- **文件**：
  **消息**：[0m[32m+                ownership_change.id.clone(),

- **文件**：
  **消息**：[0m[32m+                deposit_response.tx_hash,

- **文件**：
  **消息**：[0m[32m+                deposit_response.block_height,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_json = serde_json::to_value(work)?;

- **文件**：
  **消息**：         let ownership_change_json = serde_json::to_value(updated_ownership_change)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_work(work_json.clone()).await?;

- **文件**：
  **消息**：[31m-        api.storage.save_ownership_change(ownership_change_json.clone()).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        api.storage

- **文件**：
  **消息**：[0m[32m+            .save_ownership_change(ownership_change_json.clone())

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Ownership changed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:213:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 閰嶇疆鏉冪泭

- **文件**：
  **消息**：     async fn configure_benefits(

- **文件**：
  **消息**：         req: ConfigureBenefitsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:225:

- **文件**：
  **消息**：             exchange_priority: req.exchange_priority,

- **文件**：
  **消息**：             transfer_permission: req.transfer_permission,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = api.core.configure_benefits(req.work_id, benefits).await?;

- **文件**：
  **消息**：         let work_json = serde_json::to_value(work)?;

- **文件**：
  **消息**：         api.storage.save_work(work_json.clone()).await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:232:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Benefits configured successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:236:

- **文件**：
  **消息**：             data: Some(work_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎴愭灉

- **文件**：
  **消息**：     async fn get_work(

- **文件**：
  **消息**：         req: GetWorkRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:244:

- **文件**：
  **消息**：         let api = RightsApi::new();

- **文件**：
  **消息**：         let work = api.core.get_work(req.work_id).await?;

- **文件**：
  **消息**：         let work_json = serde_json::to_value(work)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Work retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:251:

- **文件**：
  **消息**：             data: Some(work_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎴愭灉鍒楄〃

- **文件**：
  **消息**：     async fn get_works(

- **文件**：
  **消息**：         req: GetWorksRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:259:

- **文件**：
  **消息**：         let api = RightsApi::new();

- **文件**：
  **消息**：         let works = api.core.get_works(req.offset, req.limit).await?;

- **文件**：
  **消息**：         let works_json = serde_json::to_value(works)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Works retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:266:

- **文件**：
  **消息**：             data: Some(works_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏉冨睘鍙樻洿璁板綍

- **文件**：
  **消息**：     async fn get_ownership_changes(

- **文件**：
  **消息**：         req: GetOwnershipChangesRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\api\mod.rs:274:

- **文件**：
  **消息**：         let api = RightsApi::new();

- **文件**：
  **消息**：         let changes = api.core.get_ownership_changes(req.work_id).await?;

- **文件**：
  **消息**：         let changes_json = serde_json::to_value(changes)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Ownership changes retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\blockchain\mod.rs:66:

- **文件**：
  **消息**：             auth_token: None,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\blockchain\mod.rs:73:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瀛樿瘉鎴愭灉

- **文件**：
  **消息**：     pub async fn deposit_work(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\blockchain\mod.rs:86:

- **文件**：
  **消息**：             deposit_time: chrono::Utc::now().to_string(),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瀛樿瘉鏉冨睘鍙樻洿

- **文件**：
  **消息**：     pub async fn deposit_ownership_change(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\blockchain\mod.rs:100:

- **文件**：
  **消息**：             deposit_time: chrono::Utc::now().to_string(),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 楠岃瘉瀛樿瘉

- **文件**：
  **消息**：     pub async fn verify_deposit(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\blockchain\mod.rs:110:

- **文件**：
  **消息**：         // 瀹為檯瀹炵幇涓紝杩欓噷搴旇璋冪敤鍖哄潡閾捐妭鐐圭殑API

- **文件**：
  **消息**：         Ok(true)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏌ヨ瀛樿瘉淇℃伅

- **文件**：
  **消息**：     pub async fn query_deposit(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:88:

- **文件**：
  **消息**：             ownership_changes: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:95:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙戝竷鎴愭灉

- **文件**：
  **消息**：     pub async fn publish_work(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:123:

- **文件**：
  **消息**：                 transfer_permission: true,

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut works = self.works.write().await;

- **文件**：
  **消息**：         works.push(work.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鐢宠纭潈

- **文件**：
  **消息**：[31m-    pub async fn apply_rights(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-        work_id: String,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<Work, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn apply_rights(&self, work_id: String) -> Result<Work, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let mut works = self.works.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_index = works

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|w| w.id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:143:

- **文件**：
  **消息**：             .ok_or("Work not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = &mut works[work_index];

- **文件**：
  **消息**：         work.confirmed = true;

- **文件**：
  **消息**：         work.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:148:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊瀛樿瘉淇℃伅

- **文件**：
  **消息**：     pub async fn update_deposit_info(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:157:

- **文件**：
  **消息**：         block_height: u64,

- **文件**：
  **消息**：     ) -> Result<Work, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut works = self.works.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_index = works

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|w| w.id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:164:

- **文件**：
  **消息**：             .ok_or("Work not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = &mut works[work_index];

- **文件**：
  **消息**：         work.tx_hash = Some(tx_hash);

- **文件**：
  **消息**：         work.block_height = Some(block_height);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:169:

- **文件**：
  **消息**：         work.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍙樻洿鏉冨睘

- **文件**：
  **消息**：     pub async fn change_ownership(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:182:

- **文件**：
  **消息**：         reason: String,

- **文件**：
  **消息**：     ) -> Result<(Work, OwnershipChange), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut works = self.works.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_index = works

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|w| w.id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:189:

- **文件**：
  **消息**：             .ok_or("Work not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = &mut works[work_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let ownership_change = OwnershipChange {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：             work_id: work_id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:202:

- **文件**：
  **消息**：             tx_hash: None,

- **文件**：
  **消息**：             block_height: None,

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         work.holder_id = to_holder_id;

- **文件**：
  **消息**：         work.holder_name = to_holder_name;

- **文件**：
  **消息**：         work.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:209:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut ownership_changes = self.ownership_changes.write().await;

- **文件**：
  **消息**：         ownership_changes.push(ownership_change.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((work.clone(), ownership_change))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊鏉冨睘鍙樻洿鐨勫瓨璇佷俊鎭?     pub async fn update_ownership_deposit_info(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:221:

- **文件**：
  **消息**：         block_height: u64,

- **文件**：
  **消息**：     ) -> Result<OwnershipChange, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut ownership_changes = self.ownership_changes.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let change_index = ownership_changes

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|c| c.id == change_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:228:

- **文件**：
  **消息**：             .ok_or("Ownership change not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let change = &mut ownership_changes[change_index];

- **文件**：
  **消息**：         change.tx_hash = Some(tx_hash);

- **文件**：
  **消息**：         change.block_height = Some(block_height);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:233:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(change.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 閰嶇疆鎴愭灉鏉冪泭

- **文件**：
  **消息**：     pub async fn configure_benefits(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:241:

- **文件**：
  **消息**：         benefits: WorkBenefits,

- **文件**：
  **消息**：     ) -> Result<Work, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut works = self.works.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work_index = works

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|w| w.id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:248:

- **文件**：
  **消息**：             .ok_or("Work not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = &mut works[work_index];

- **文件**：
  **消息**：         work.benefits = benefits;

- **文件**：
  **消息**：         work.updated_at = chrono::Utc::now();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:253:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎴愭灉

- **文件**：
  **消息**：     pub async fn get_work(&self, work_id: String) -> Result<Work, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let works = self.works.read().await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:260:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let work = works

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .find(|w| w.id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:264:

- **文件**：
  **消息**：             .ok_or("Work not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎴愭灉鍒楄〃

- **文件**：
  **消息**：     pub async fn get_works(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:273:

- **文件**：
  **消息**：         limit: u64,

- **文件**：
  **消息**：     ) -> Result<Vec<Work>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let works = self.works.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：[31m-        let end = if end > works.len() {

- **文件**：
  **消息**：[0m[31m-            works.len()

- **文件**：
  **消息**：[0m[31m-        } else {

- **文件**：
  **消息**：[0m[31m-            end

- **文件**：
  **消息**：[0m[31m-        };

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let end = if end > works.len() { works.len() } else { end };

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(works[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏉冨睘鍙樻洿璁板綍

- **文件**：
  **消息**：     pub async fn get_ownership_changes(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:291:

- **文件**：
  **消息**：         work_id: String,

- **文件**：
  **消息**：     ) -> Result<Vec<OwnershipChange>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let ownership_changes = self.ownership_changes.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let changes = ownership_changes

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|c| c.work_id == work_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\core\mod.rs:298:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(changes)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:1:

- **文件**：
  **消息**：[31m-pub mod core;

- **文件**：
  **消息**：[0m[32m+pub mod api;

- **文件**：
  **消息**：[0m pub mod blockchain;

- **文件**：
  **消息**：[32m+pub mod core;

- **文件**：
  **消息**：[0m pub mod storage;

- **文件**：
  **消息**：[31m-pub mod api;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 鍘讳腑蹇冨寲纭潈绯荤粺妯″潡

- **文件**：
  **消息**：[31m-/// 

- **文件**：
  **消息**：[0m[32m+///

- **文件**：
  **消息**：[0m /// 璐熻矗涓哄悇绫绘暟瀛楄祫浜ф彁渚涘畨鍏ㄣ€佸彲闈犵殑鏉冨睘璇佹槑鏂规

- **文件**：
  **消息**： /// 鏀寔鎴愭灉鍙戝竷銆佷竴閿‘鏉冪敵璇枫€侀摼涓婂瓨璇併€佺‘鏉冨睍绀恒€佹潈灞炲彉鏇淬€佹潈鐩婇厤缃瓑鍔熻兘

- **文件**：
  **消息**： #[derive(Debug)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:25:

- **文件**：
  **消息**：             api: api::RightsApi::new(),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖栨ā鍧?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:34:

- **文件**：
  **消息**：         self.api.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏍稿績閫昏緫

- **文件**：
  **消息**：     pub fn core(&self) -> &core::RightsCore {

- **文件**：
  **消息**：         &self.core

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:41:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鍖哄潡閾惧鎴风

- **文件**：
  **消息**：     pub fn blockchain(&self) -> &blockchain::BlockchainClient {

- **文件**：
  **消息**：         &self.blockchain

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:46:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇瀛樺偍妯″潡

- **文件**：
  **消息**：     pub fn storage(&self) -> &storage::RightsStorage {

- **文件**：
  **消息**：         &self.storage

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\mod.rs:51:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇API妯″潡

- **文件**：
  **消息**：     pub fn api(&self) -> &api::RightsApi {

- **文件**：
  **消息**：         &self.api

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:32:

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒涘缓鏁版嵁鐩綍

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:40:

- **文件**：
  **消息**：         if !data_path.exists() {

- **文件**：
  **消息**：             std::fs::create_dir_all(data_path)?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鎴愭灉瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let works_path = data_path.join(&self.config.works_file);

- **文件**：
  **消息**：         if !works_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:47:

- **文件**：
  **消息**：             let file = File::create(works_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鏉冨睘鍙樻洿璁板綍瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let changes_path = data_path.join(&self.config.ownership_changes_file);

- **文件**：
  **消息**：         if !changes_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:54:

- **文件**：
  **消息**：             let file = File::create(changes_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鎴愭灉

- **文件**：
  **消息**：[31m-    pub async fn save_work(&self, work: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_work(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        work: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let works_path = data_path.join(&self.config.works_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&works_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:69:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut works: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let work_id = work["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = works.iter().position(|w| w["id"].as_str().unwrap_or_default() == work_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = works

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|w| w["id"].as_str().unwrap_or_default() == work_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             works[index] = work;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             works.push(work);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:79:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&works_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &works)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:84:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鏉冨睘鍙樻洿璁板綍

- **文件**：
  **消息**：     pub async fn save_ownership_change(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:92:

- **文件**：
  **消息**：     ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let changes_path = data_path.join(&self.config.ownership_changes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&changes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:99:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut changes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let change_id = change["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = changes.iter().position(|c| c["id"].as_str().unwrap_or_default() == change_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = changes

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|c| c["id"].as_str().unwrap_or_default() == change_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             changes[index] = change;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             changes.push(change);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:109:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&changes_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &changes)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:114:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎴愭灉

- **文件**：
  **消息**：[31m-    pub async fn load_work(&self, work_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_work(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        work_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let works_path = data_path.join(&self.config.works_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&works_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:126:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let works: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鎴愭灉

- **文件**：
  **消息**：[31m-        let work = works.into_iter().find(|w| w["id"].as_str().unwrap_or_default() == work_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let work = works

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|w| w["id"].as_str().unwrap_or_default() == work_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(work)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夋垚鏋?[31m-    pub async fn load_all_works(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_works(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let works_path = data_path.join(&self.config.works_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&works_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:144:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let works: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(works)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鏉冨睘鍙樻洿璁板綍

- **文件**：
  **消息**：     pub async fn load_ownership_changes(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:155:

- **文件**：
  **消息**：     ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let changes_path = data_path.join(&self.config.ownership_changes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&changes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:162:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let changes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑烘寚瀹氭垚鏋滅殑鍙樻洿璁板綍

- **文件**：
  **消息**：         let filtered_changes = changes

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:169:

- **文件**：
  **消息**：             .filter(|c| c["work_id"].as_str().unwrap_or_default() == work_id)

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(filtered_changes)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夋潈灞炲彉鏇磋褰?[31m-    pub async fn load_all_ownership_changes(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_ownership_changes(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let changes_path = data_path.join(&self.config.ownership_changes_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&changes_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\rights\storage\mod.rs:183:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let changes: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(changes)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:1:

- **文件**：
  **消息**：[31m-use axum::{Router}; use serde::{Deserialize, Serialize}; use crate::user::core::{UserCore, ExpType}; use crate::user::storage::UserStorage;

- **文件**：
  **消息**：[0m[32m+use crate::user::core::{ExpType, UserCore};

- **文件**：
  **消息**：[0m[32m+use crate::user::storage::UserStorage;

- **文件**：
  **消息**：[0m[32m+use axum::Router;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// API璇锋眰鍜屽搷搴旂粨鏋? #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:22:

- **文件**：
  **消息**： }

- **文件**：
  **消息**： 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：[31m-pub struct GetLevelsRequest {

- **文件**：
  **消息**：[0m[31m-}

- **文件**：
  **消息**：[0m[32m+pub struct GetLevelsRequest {}

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：[31m-pub struct GetTasksRequest {

- **文件**：
  **消息**：[0m[31m-}

- **文件**：
  **消息**：[0m[32m+pub struct GetTasksRequest {}

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**： pub struct CompleteTaskRequest {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:68:

- **文件**：
  **消息**：     pub fn new() -> Self {

- **文件**：
  **消息**：         let core = UserCore::new();

- **文件**：
  **消息**：         let storage = UserStorage::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let router = Router::new();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             core,

- **文件**：
  **消息**：             storage,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:77:

- **文件**：
  **消息**：             router,

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:84:

- **文件**：
  **消息**：         self.storage.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇璺敱鍣?     pub fn router(&self) -> &Router {

- **文件**：
  **消息**：         &self.router

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:91:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：     async fn get_user_info(

- **文件**：
  **消息**：         req: GetUserInfoRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:97:

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：         let user = api.core.get_user_info(req.user_id).await?;

- **文件**：
  **消息**：         let user_json = serde_json::to_value(user)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "User info retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:104:

- **文件**：
  **消息**：             data: Some(user_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澧炲姞鐢ㄦ埛缁忛獙鍊?     async fn add_exp(

- **文件**：
  **消息**：         req: AddExpRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:111:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：[31m-        let (user, exp_record) = api.core.add_exp(

- **文件**：
  **消息**：[0m[31m-            req.user_id,

- **文件**：
  **消息**：[0m[31m-            req.amount,

- **文件**：
  **消息**：[0m[31m-            req.exp_type,

- **文件**：
  **消息**：[0m[31m-            req.business_id,

- **文件**：
  **消息**：[0m[31m-            req.description,

- **文件**：
  **消息**：[0m[31m-        ).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (user, exp_record) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .add_exp(

- **文件**：
  **消息**：[0m[32m+                req.user_id,

- **文件**：
  **消息**：[0m[32m+                req.amount,

- **文件**：
  **消息**：[0m[32m+                req.exp_type,

- **文件**：
  **消息**：[0m[32m+                req.business_id,

- **文件**：
  **消息**：[0m[32m+                req.description,

- **文件**：
  **消息**：[0m[32m+            )

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_json = serde_json::to_value(user)?;

- **文件**：
  **消息**：         let exp_record_json = serde_json::to_value(exp_record)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_user(user_json.clone()).await?;

- **文件**：
  **消息**：         api.storage.save_exp_record(exp_record_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Experience added successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:133:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€鏌ョ敤鎴锋潈闄?     async fn check_permission(

- **文件**：
  **消息**：         req: CheckPermissionRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:140:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：[31m-        let has_permission = api.core.check_permission(req.user_id, req.permission).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let has_permission = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .check_permission(req.user_id, req.permission)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Permission checked successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:149:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夌瓑绾ч厤缃?     async fn get_levels(

- **文件**：
  **消息**：         _req: GetLevelsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:157:

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：         let levels = api.core.get_all_levels().await?;

- **文件**：
  **消息**：         let levels_json = serde_json::to_value(levels)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Levels retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:164:

- **文件**：
  **消息**：             data: Some(levels_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夋垚闀夸换鍔?     async fn get_tasks(

- **文件**：
  **消息**：         _req: GetTasksRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:172:

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：         let tasks = api.core.get_all_growth_tasks().await?;

- **文件**：
  **消息**：         let tasks_json = serde_json::to_value(tasks)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Tasks retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:179:

- **文件**：
  **消息**：             data: Some(tasks_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瀹屾垚鎴愰暱浠诲姟

- **文件**：
  **消息**：     async fn complete_task(

- **文件**：
  **消息**：         req: CompleteTaskRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:186:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：[31m-        let (user, task) = api.core.complete_growth_task(req.user_id, req.task_id).await?;

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let (user, task) = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .complete_growth_task(req.user_id, req.task_id)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_json = serde_json::to_value(user)?;

- **文件**：
  **消息**：         let task_json = serde_json::to_value(task)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_user(user_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Task completed successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:201:

- **文件**：
  **消息**：             })),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛缁忛獙鍊艰褰?     async fn get_exp_records(

- **文件**：
  **消息**：         req: GetExpRecordsRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:208:

- **文件**：
  **消息**：     ) -> Result<ApiResponse<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：[31m-        let records = api.core.get_user_exp_records(req.user_id, req.offset, req.limit).await?;

- **文件**：
  **消息**：[0m[32m+        let records = api

- **文件**：
  **消息**：[0m[32m+            .core

- **文件**：
  **消息**：[0m[32m+            .get_user_exp_records(req.user_id, req.offset, req.limit)

- **文件**：
  **消息**：[0m[32m+            .await?;

- **文件**：
  **消息**：[0m         let records_json = serde_json::to_value(records)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Exp records retrieved successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:216:

- **文件**：
  **消息**：             data: Some(records_json),

- **文件**：
  **消息**：         })

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊鐢ㄦ埛鐧诲綍鏃堕棿

- **文件**：
  **消息**：     async fn update_login(

- **文件**：
  **消息**：         req: UpdateLoginRequest,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\api\mod.rs:224:

- **文件**：
  **消息**：         let api = UserApi::new();

- **文件**：
  **消息**：         let user = api.core.update_login_time(req.user_id).await?;

- **文件**：
  **消息**：         let user_json = serde_json::to_value(user)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         api.storage.save_user(user_json.clone()).await?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(ApiResponse {

- **文件**：
  **消息**：             success: true,

- **文件**：
  **消息**：             message: "Login time updated successfully".to_string(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::sync::Arc; use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::sync::Arc;

- **文件**：
  **消息**：[0m[32m+use tokio::sync::RwLock;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 鐢ㄦ埛绛夌骇

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:131:

- **文件**：
  **消息**：             id: 3,

- **文件**：
  **消息**：             name: "涓撲笟".to_string(),

- **文件**：
  **消息**：             required_exp: 5000,

- **文件**：
  **消息**：[31m-            permissions: vec!["basic_access".to_string(), "creation_access".to_string(), "advanced_access".to_string()],

- **文件**：
  **消息**：[0m[31m-            privileges: vec!["鍩虹璁块棶鏉冮檺".to_string(), "鍒涗綔鏉冮檺".to_string(), "楂樼骇鍔熻兘璁块棶".to_string()],

- **文件**：
  **消息**：[0m[32m+            permissions: vec![

- **文件**：
  **消息**：[0m[32m+                "basic_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "creation_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "advanced_access".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m[32m+            privileges: vec![

- **文件**：
  **消息**：[0m[32m+                "鍩虹璁块棶鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "鍒涗綔鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "楂樼骇鍔熻兘璁块棶".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m         });

- **文件**：
  **消息**：         levels.push(UserLevel {

- **文件**：
  **消息**：             id: 4,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:139:

- **文件**：
  **消息**：             name: "涓撳".to_string(),

- **文件**：
  **消息**：             required_exp: 20000,

- **文件**：
  **消息**：[31m-            permissions: vec!["basic_access".to_string(), "creation_access".to_string(), "advanced_access".to_string(), "expert_access".to_string()],

- **文件**：
  **消息**：[0m[31m-            privileges: vec!["鍩虹璁块棶鏉冮檺".to_string(), "鍒涗綔鏉冮檺".to_string(), "楂樼骇鍔熻兘璁块棶".to_string(), "涓撳鐗规潈".to_string()],

- **文件**：
  **消息**：[0m[32m+            permissions: vec![

- **文件**：
  **消息**：[0m[32m+                "basic_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "creation_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "advanced_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "expert_access".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m[32m+            privileges: vec![

- **文件**：
  **消息**：[0m[32m+                "鍩虹璁块棶鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "鍒涗綔鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "楂樼骇鍔熻兘璁块棶".to_string(),

- **文件**：
  **消息**：[0m[32m+                "涓撳鐗规潈".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m         });

- **文件**：
  **消息**：         levels.push(UserLevel {

- **文件**：
  **消息**：             id: 5,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:146:

- **文件**：
  **消息**：             name: "澶у笀".to_string(),

- **文件**：
  **消息**：             required_exp: 100000,

- **文件**：
  **消息**：[31m-            permissions: vec!["basic_access".to_string(), "creation_access".to_string(), "advanced_access".to_string(), "expert_access".to_string(), "master_access".to_string()],

- **文件**：
  **消息**：[0m[31m-            privileges: vec!["鍩虹璁块棶鏉冮檺".to_string(), "鍒涗綔鏉冮檺".to_string(), "楂樼骇鍔熻兘璁块棶".to_string(), "涓撳鐗规潈".to_string(), "澶у笀鐗规潈".to_string()],

- **文件**：
  **消息**：[0m[32m+            permissions: vec![

- **文件**：
  **消息**：[0m[32m+                "basic_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "creation_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "advanced_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "expert_access".to_string(),

- **文件**：
  **消息**：[0m[32m+                "master_access".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m[32m+            privileges: vec![

- **文件**：
  **消息**：[0m[32m+                "鍩虹璁块棶鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "鍒涗綔鏉冮檺".to_string(),

- **文件**：
  **消息**：[0m[32m+                "楂樼骇鍔熻兘璁块棶".to_string(),

- **文件**：
  **消息**：[0m[32m+                "涓撳鐗规潈".to_string(),

- **文件**：
  **消息**：[0m[32m+                "澶у笀鐗规潈".to_string(),

- **文件**：
  **消息**：[0m[32m+            ],

- **文件**：
  **消息**：[0m         });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut growth_tasks = Vec::new();

- **文件**：
  **消息**：         // 榛樿鎴愰暱浠诲姟

- **文件**：
  **消息**：         growth_tasks.push(GrowthTask {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:184:

- **文件**：
  **消息**：             level_requirement: None,

- **文件**：
  **消息**：             repeatable: true,

- **文件**：
  **消息**：         });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Self {

- **文件**：
  **消息**：             levels: Arc::new(RwLock::new(levels)),

- **文件**：
  **消息**：             users: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:192:

- **文件**：
  **消息**：             exp_records: Arc::new(RwLock::new(Vec::new())),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒濆鍖栭€昏緫

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:199:

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：     pub async fn get_user_info(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:205:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<UserInfo, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let users = self.users.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if let Some(user) = users.iter().find(|u| u.user_id == user_id) {

- **文件**：
  **消息**：             Ok(user.clone())

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:221:

- **文件**：
  **消息**：                 permissions: vec!["basic_access".to_string()],

- **文件**：
  **消息**：                 completed_tasks: Vec::new(),

- **文件**：
  **消息**：             };

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             let mut users_write = self.users.write().await;

- **文件**：
  **消息**：             users_write.push(default_user.clone());

- **文件**：
  **消息**：[31m-            

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m             Ok(default_user)

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:231:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 澧炲姞鐢ㄦ埛缁忛獙鍊?     pub async fn add_exp(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:241:

- **文件**：
  **消息**：         if amount == 0 {

- **文件**：
  **消息**：             return Err("Amount must be positive".into());

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut users = self.users.write().await;

- **文件**：
  **消息**：         let levels = self.levels.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_index = users

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|u| u.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:263:

- **文件**：
  **消息**：                 });

- **文件**：
  **消息**：                 users.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user = &mut users[user_index];

- **文件**：
  **消息**：         user.current_exp += amount;

- **文件**：
  **消息**：         user.total_exp += amount;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:270:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹂渶瑕佸崌绾?         let mut new_level = user.current_level;

- **文件**：
  **消息**：         for level in levels.iter().rev() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:276:

- **文件**：
  **消息**：                 break;

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if new_level > user.current_level {

- **文件**：
  **消息**：             user.current_level = new_level;

- **文件**：
  **消息**：             // 鏇存柊鏉冮檺

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:284:

- **文件**：
  **消息**：                 user.permissions = level.permissions.clone();

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let exp_record = ExpRecord {

- **文件**：
  **消息**：             id: uuid::Uuid::new_v4().to_string(),

- **文件**：
  **消息**：             user_id: user_id.clone(),

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:294:

- **文件**：
  **消息**：             description,

- **文件**：
  **消息**：             created_at: chrono::Utc::now(),

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut exp_records = self.exp_records.write().await;

- **文件**：
  **消息**：         exp_records.push(exp_record.clone());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((user.clone(), exp_record))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 妫€鏌ョ敤鎴锋潈闄?     pub async fn check_permission(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:310:

- **文件**：
  **消息**：         let user = self.get_user_info(user_id).await?;

- **文件**：
  **消息**：         Ok(user.permissions.contains(&permission))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛绛夌骇淇℃伅

- **文件**：
  **消息**：     pub async fn get_user_level(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:323:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Level not found".into())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夌瓑绾т俊鎭?[31m-    pub async fn get_all_levels(

- **文件**：
  **消息**：[0m[31m-        &self,

- **文件**：
  **消息**：[0m[31m-    ) -> Result<Vec<UserLevel>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn get_all_levels(&self) -> Result<Vec<UserLevel>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let levels = self.levels.read().await;

- **文件**：
  **消息**：         Ok(levels.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:334:

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊鐢ㄦ埛绛夌骇淇℃伅

- **文件**：
  **消息**：     pub async fn update_level(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:338:

- **文件**：
  **消息**：         level: UserLevel,

- **文件**：
  **消息**：     ) -> Result<UserLevel, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut levels = self.levels.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let level_index = levels

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|l| l.id == level.id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:346:

- **文件**：
  **消息**：                 levels.push(level.clone());

- **文件**：
  **消息**：                 levels.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         levels[level_index] = level.clone();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(level)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎴愰暱浠诲姟

- **文件**：
  **消息**：     pub async fn get_growth_task(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:364:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Task not found".into())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鎵€鏈夋垚闀夸换鍔?     pub async fn get_all_growth_tasks(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:372:

- **文件**：
  **消息**：         let growth_tasks = self.growth_tasks.read().await;

- **文件**：
  **消息**：         Ok(growth_tasks.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 瀹屾垚鎴愰暱浠诲姟

- **文件**：
  **消息**：     pub async fn complete_growth_task(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:385:

- **文件**：
  **消息**：             .find(|t| t.id == task_id)

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .ok_or("Task not found")?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut users = self.users.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_index = users

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|u| u.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:405:

- **文件**：
  **消息**：                 });

- **文件**：
  **消息**：                 users.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user = &mut users[user_index];

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ヤ换鍔℃槸鍚﹀凡瀹屾垚

- **文件**：
  **消息**：         if !task.repeatable && user.completed_tasks.contains(&task_id) {

- **文件**：
  **消息**：             return Err("Task already completed".into());

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:414:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ョ瓑绾ч檺鍒?         if let Some(level_req) = task.level_requirement {

- **文件**：
  **消息**：             if user.current_level < level_req {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:419:

- **文件**：
  **消息**：                 return Err("Level requirement not met".into());

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 澧炲姞缁忛獙鍊煎拰绉垎

- **文件**：
  **消息**：         user.current_exp += task.exp_reward;

- **文件**：
  **消息**：         user.total_exp += task.exp_reward;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:426:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏍囪浠诲姟涓哄畬鎴?         if !task.repeatable {

- **文件**：
  **消息**：             user.completed_tasks.push(task_id.clone());

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:430:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹂渶瑕佸崌绾?         let levels = self.levels.read().await;

- **文件**：
  **消息**：         let mut new_level = user.current_level;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:438:

- **文件**：
  **消息**：                 break;

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         if new_level > user.current_level {

- **文件**：
  **消息**：             user.current_level = new_level;

- **文件**：
  **消息**：             // 鏇存柊鏉冮檺

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:446:

- **文件**：
  **消息**：                 user.permissions = level.permissions.clone();

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok((user.clone(), task))

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鐢ㄦ埛缁忛獙鍊艰褰?     pub async fn get_user_exp_records(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:458:

- **文件**：
  **消息**：         limit: u64,

- **文件**：
  **消息**：     ) -> Result<Vec<ExpRecord>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let exp_records = self.exp_records.read().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let filtered_records: Vec<ExpRecord> = exp_records

- **文件**：
  **消息**：             .iter()

- **文件**：
  **消息**：             .filter(|r| r.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:465:

- **文件**：
  **消息**：             .cloned()

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：         let end = if end > filtered_records.len() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:472:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(filtered_records[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鏇存柊鐢ㄦ埛鐧诲綍鏃堕棿

- **文件**：
  **消息**：     pub async fn update_login_time(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:482:

- **文件**：
  **消息**：         user_id: String,

- **文件**：
  **消息**：     ) -> Result<UserInfo, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let mut users = self.users.write().await;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user_index = users

- **文件**：
  **消息**：             .iter_mut()

- **文件**：
  **消息**：             .position(|u| u.user_id == user_id)

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\core\mod.rs:501:

- **文件**：
  **消息**：                 });

- **文件**：
  **消息**：                 users.len() - 1

- **文件**：
  **消息**：             });

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let user = &mut users[user_index];

- **文件**：
  **消息**：         user.last_login_at = Some(chrono::Utc::now());

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user.clone())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\mod.rs:1:

- **文件**：
  **消息**：[31m-pub mod core; pub mod storage; pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod api;

- **文件**：
  **消息**：[0m[32m+pub mod core;

- **文件**：
  **消息**：[0m[32m+pub mod storage;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 鐢ㄦ埛鎴愰暱涓庢潈闄愮郴缁熸ā鍧?[31m-/// 

- **文件**：
  **消息**：[0m[32m+///

- **文件**：
  **消息**：[0m /// 璐熻矗绠＄悊鐢ㄦ埛鐨勭瓑绾т綋绯汇€佹潈闄愭帶鍒跺拰鎴愰暱璺緞

- **文件**：
  **消息**： /// 鏀寔绛夌骇閰嶇疆銆佹潈闄愮鐞嗐€佹垚闀夸换鍔°€佺瓑绾ф檵鍗囩瓑鍔熻兘

- **文件**：
  **消息**： #[derive(Debug)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\mod.rs:20:

- **文件**：
  **消息**：             api: api::UserApi::new(),

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖栨ā鍧?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         self.core.init().await?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\mod.rs:28:

- **文件**：
  **消息**：         self.api.init().await?;

- **文件**：
  **消息**：         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇鏍稿績閫昏緫

- **文件**：
  **消息**：     pub fn core(&self) -> &core::UserCore {

- **文件**：
  **消息**：         &self.core

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\mod.rs:35:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇瀛樺偍妯″潡

- **文件**：
  **消息**：     pub fn storage(&self) -> &storage::UserStorage {

- **文件**：
  **消息**：         &self.storage

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\mod.rs:40:

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鑾峰彇API妯″潡

- **文件**：
  **消息**：     pub fn api(&self) -> &api::UserApi {

- **文件**：
  **消息**：         &self.api

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:1:

- **文件**：
  **消息**：[31m-use serde::{Deserialize, Serialize}; use std::fs::File; use std::io::Read; use std::path::Path;

- **文件**：
  **消息**：[0m[32m+use serde::{Deserialize, Serialize};

- **文件**：
  **消息**：[0m[32m+use std::fs::File;

- **文件**：
  **消息**：[0m[32m+use std::io::Read;

- **文件**：
  **消息**：[0m[32m+use std::path::Path;

- **文件**：
  **消息**：[0m 

- **文件**：
  **消息**： /// 瀛樺偍閰嶇疆

- **文件**：
  **消息**： #[derive(Debug, Serialize, Deserialize)]

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:35:

- **文件**：
  **消息**：             },

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍒濆鍖?     pub async fn init(&self) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         // 鍒涘缓鏁版嵁鐩綍

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:43:

- **文件**：
  **消息**：         if !data_path.exists() {

- **文件**：
  **消息**：             std::fs::create_dir_all(data_path)?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鐢ㄦ埛淇℃伅瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let users_path = data_path.join(&self.config.users_file);

- **文件**：
  **消息**：         if !users_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:50:

- **文件**：
  **消息**：             let file = File::create(users_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓绛夌骇閰嶇疆瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let levels_path = data_path.join(&self.config.levels_file);

- **文件**：
  **消息**：         if !levels_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:57:

- **文件**：
  **消息**：             let file = File::create(levels_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓鎴愰暱浠诲姟瀛樺偍鏂囦欢

- **文件**：
  **消息**：         let tasks_path = data_path.join(&self.config.tasks_file);

- **文件**：
  **消息**：         if !tasks_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:64:

- **文件**：
  **消息**：             let file = File::create(tasks_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍒涘缓缁忛獙鍊艰褰曞瓨鍌ㄦ枃浠?         let exp_records_path = data_path.join(&self.config.exp_records_file);

- **文件**：
  **消息**：         if !exp_records_path.exists() {

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:71:

- **文件**：
  **消息**：             let file = File::create(exp_records_path)?;

- **文件**：
  **消息**：             serde_json::to_writer(file, &Vec::<serde_json::Value>::new())?;

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：[31m-    pub async fn save_user(&self, user: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_user(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let users_path = data_path.join(&self.config.users_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&users_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:86:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut users: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let user_id = user["user_id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = users.iter().position(|u| u["user_id"].as_str().unwrap_or_default() == user_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = users

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|u| u["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             users[index] = user;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             users.push(user);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:96:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&users_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &users)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:101:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨绛夌骇閰嶇疆

- **文件**：
  **消息**：[31m-    pub async fn save_level(&self, level: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_level(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        level: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let levels_path = data_path.join(&self.config.levels_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&levels_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:113:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut levels: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let level_id = level["id"].as_u64().unwrap_or_default() as u32;

- **文件**：
  **消息**：[31m-        if let Some(index) = levels.iter().position(|l| l["id"].as_u64().unwrap_or_default() as u32 == level_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = levels

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|l| l["id"].as_u64().unwrap_or_default() as u32 == level_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             levels[index] = level;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             levels.push(level);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:123:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&levels_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &levels)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:128:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨鎴愰暱浠诲姟

- **文件**：
  **消息**：[31m-    pub async fn save_task(&self, task: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_task(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        task: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let tasks_path = data_path.join(&self.config.tasks_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&tasks_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:140:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut tasks: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let task_id = task["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = tasks.iter().position(|t| t["id"].as_str().unwrap_or_default() == task_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = tasks

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|t| t["id"].as_str().unwrap_or_default() == task_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             tasks[index] = task;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             tasks.push(task);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:150:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&tasks_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &tasks)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:155:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 淇濆瓨缁忛獙鍊艰褰?[31m-    pub async fn save_exp_record(&self, record: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn save_exp_record(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        record: serde_json::Value,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let exp_records_path = data_path.join(&self.config.exp_records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&exp_records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:167:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 妫€鏌ユ槸鍚﹀凡瀛樺湪

- **文件**：
  **消息**：         let record_id = record["id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：[31m-        if let Some(index) = records.iter().position(|r| r["id"].as_str().unwrap_or_default() == record_id) {

- **文件**：
  **消息**：[0m[32m+        if let Some(index) = records

- **文件**：
  **消息**：[0m[32m+            .iter()

- **文件**：
  **消息**：[0m[32m+            .position(|r| r["id"].as_str().unwrap_or_default() == record_id)

- **文件**：
  **消息**：[0m[32m+        {

- **文件**：
  **消息**：[0m             records[index] = record;

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             records.push(record);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:177:

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&exp_records_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &records)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:182:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：[31m-    pub async fn load_user(&self, user_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_user(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        user_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let users_path = data_path.join(&self.config.users_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&users_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:194:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let users: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘鐢ㄦ埛

- **文件**：
  **消息**：[31m-        let user = users.into_iter().find(|u| u["user_id"].as_str().unwrap_or_default() == user_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let user = users

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|u| u["user_id"].as_str().unwrap_or_default() == user_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夌敤鎴蜂俊鎭?[31m-    pub async fn load_all_users(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_users(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let users_path = data_path.join(&self.config.users_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&users_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:212:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let users: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(users)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇绛夌骇閰嶇疆

- **文件**：
  **消息**：[31m-    pub async fn load_level(&self, level_id: u32) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_level(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        level_id: u32,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let levels_path = data_path.join(&self.config.levels_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&levels_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:227:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let levels: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘绛夌骇

- **文件**：
  **消息**：[31m-        let level = levels.into_iter().find(|l| l["id"].as_u64().unwrap_or_default() as u32 == level_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let level = levels

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|l| l["id"].as_u64().unwrap_or_default() as u32 == level_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(level)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夌瓑绾ч厤缃?[31m-    pub async fn load_all_levels(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_levels(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let levels_path = data_path.join(&self.config.levels_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&levels_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:245:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let levels: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(levels)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎴愰暱浠诲姟

- **文件**：
  **消息**：[31m-    pub async fn load_task(&self, task_id: &str) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_task(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+        task_id: &str,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let tasks_path = data_path.join(&self.config.tasks_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&tasks_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:260:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let tasks: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鏌ユ壘浠诲姟

- **文件**：
  **消息**：[31m-        let task = tasks.into_iter().find(|t| t["id"].as_str().unwrap_or_default() == task_id);

- **文件**：
  **消息**：[0m[31m-        

- **文件**：
  **消息**：[0m[32m+        let task = tasks

- **文件**：
  **消息**：[0m[32m+            .into_iter()

- **文件**：
  **消息**：[0m[32m+            .find(|t| t["id"].as_str().unwrap_or_default() == task_id);

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(task)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鎵€鏈夋垚闀夸换鍔?[31m-    pub async fn load_all_tasks(&self) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m[32m+    pub async fn load_all_tasks(

- **文件**：
  **消息**：[0m[32m+        &self,

- **文件**：
  **消息**：[0m[32m+    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：[0m         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let tasks_path = data_path.join(&self.config.tasks_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&tasks_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:278:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let tasks: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(tasks)

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鍔犺浇鐢ㄦ埛缁忛獙鍊艰褰?     pub async fn load_user_exp_records(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:291:

- **文件**：
  **消息**：     ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let exp_records_path = data_path.join(&self.config.exp_records_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&exp_records_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:298:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let records: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 杩囨护鍑虹敤鎴风殑璁板綍

- **文件**：
  **消息**：         let user_records: Vec<serde_json::Value> = records

- **文件**：
  **消息**：             .into_iter()

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:305:

- **文件**：
  **消息**：             .filter(|r| r["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：             .collect();

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 搴旂敤鍒嗛〉

- **文件**：
  **消息**：         let start = offset as usize;

- **文件**：
  **消息**：         let end = (offset + limit) as usize;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:313:

- **文件**：
  **消息**：         } else {

- **文件**：
  **消息**：             end

- **文件**：
  **消息**：         };

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(user_records[start..end].to_vec())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     /// 鎵归噺淇濆瓨鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：     pub async fn batch_save_users(

- **文件**：
  **消息**：         &self,

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:324:

- **文件**：
  **消息**：     ) -> Result<(), Box<dyn std::error::Error>> {

- **文件**：
  **消息**：         let data_path = Path::new(&self.config.data_dir);

- **文件**：
  **消息**：         let users_path = data_path.join(&self.config.users_file);

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 璇诲彇鐜版湁鏁版嵁

- **文件**：
  **消息**：         let mut file = File::open(&users_path)?;

- **文件**：
  **消息**：         let mut content = String::new();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:331:

- **文件**：
  **消息**：         file.read_to_string(&mut content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         let mut existing_users: Vec<serde_json::Value> = serde_json::from_str(&content)?;

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍚堝苟鐢ㄦ埛淇℃伅

- **文件**：
  **消息**：         for user in users {

- **文件**：
  **消息**：             let user_id = user["user_id"].as_str().unwrap_or_default();

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:338:

- **文件**：
  **消息**：[31m-            if let Some(index) = existing_users.iter().position(|u| u["user_id"].as_str().unwrap_or_default() == user_id) {

- **文件**：
  **消息**：[0m[32m+            if let Some(index) = existing_users

- **文件**：
  **消息**：[0m[32m+                .iter()

- **文件**：
  **消息**：[0m[32m+                .position(|u| u["user_id"].as_str().unwrap_or_default() == user_id)

- **文件**：
  **消息**：[0m[32m+            {

- **文件**：
  **消息**：[0m                 existing_users[index] = user;

- **文件**：
  **消息**：             } else {

- **文件**：
  **消息**：                 existing_users.push(user);

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:342:

- **文件**：
  **消息**：             }

- **文件**：
  **消息**：         }

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         // 鍐欏洖鏂囦欢

- **文件**：
  **消息**：         let mut file = File::create(&users_path)?;

- **文件**：
  **消息**：         serde_json::to_writer_pretty(&mut file, &existing_users)?;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\user\storage\mod.rs:348:

- **文件**：
  **消息**：[31m-        

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m         Ok(())

- **文件**：
  **消息**：     }

- **文件**：
  **消息**： }

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:684:

- **文件**：
  **消息**： 

- **文件**：
  **消息**：     // 8. 涓氬姟妯″潡鍒濆鍖?     info!("Initializing business modules...");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     // 鍒濆鍖栧幓涓績鍖栫‘鏉冩ā鍧?     let rights_module = RightsModule::new();

- **文件**：
  **消息**：     app_state.set_rights_module(rights_module).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:691:

- **文件**：
  **消息**：     info!("RightsModule initialized");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     // 鍒濆鍖栫Н鍒嗙敓鎬佹ā鍧?     let points_module = PointsModule::new();

- **文件**：
  **消息**：     app_state.set_points_module(points_module).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:696:

- **文件**：
  **消息**：     info!("PointsModule initialized");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     // 鍒濆鍖栫敤鎴锋垚闀夸笌鏉冮檺妯″潡

- **文件**：
  **消息**：     let user_module = UserModule::new();

- **文件**：
  **消息**：     app_state.set_user_module(user_module).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:701:

- **文件**：
  **消息**：     info!("UserModule initialized");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     // 鍒濆鍖栭槻娆鸿瘓淇濋殰妯″潡

- **文件**：
  **消息**：     let fraud_module = FraudModule::new();

- **文件**：
  **消息**：     app_state.set_fraud_module(fraud_module).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:706:

- **文件**：
  **消息**：     info!("FraudModule initialized");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     // 鍒濆鍖栨帹骞垮紩娴佸拰鍒烘縺瑁傚彉妯″潡

- **文件**：
  **消息**：     let referral_module = ReferralModule::new();

- **文件**：
  **消息**：     app_state.set_referral_module(referral_module).await;

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:711:

- **文件**：
  **消息**：     info!("ReferralModule initialized");

- **文件**：
  **消息**：[31m-    

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m     info!("All business modules initialized");

- **文件**：
  **消息**： 

- **文件**：
  **消息**：     // 鍒涘缓杩唬API

- **文件**：
  **消息**：Diff in \\?\F:\YMAxum\src\main.rs:1034:

- **文件**：
  **消息**：                 let cache_status = state.get_cache_status().await;

- **文件**：
  **消息**：                 // 鑾峰彇杩愯鏃堕棿

- **文件**：
  **消息**：                 let uptime = state.uptime();

- **文件**：
  **消息**：[31m-                

- **文件**：
  **消息**：[0m[32m+

- **文件**：
  **消息**：[0m                 // 鑾峰彇涓氬姟妯″潡鐘舵€?                 let rights_status = state.get_rights_module().await.is_some();

- **文件**：
  **消息**：                 let points_status = state.get_points_module().await.is_some();

- **文件**：
  **消息**：@{Exception=; TargetObject=Error: file `F:\YMAxum\examples\basicapp.rs` does not exist; CategoryInfo=; FullyQualifiedErrorId=NativeCommandError; ErrorDetails=; InvocationInfo=; ScriptStackTrace=at Run-Code-Formatting-Check, F:\YMAxum\scripts\automated_code_quality.ps1: line 148
at <ScriptBlock>, F:\YMAxum\scripts\automated_code_quality.ps1: line 1182
at <ScriptBlock>, <No file>: line 1; PipelineIterationInfo=System.Object[]; PSMessageDetails=}

- **文件**：
  **消息**：@{Exception=; TargetObject=; CategoryInfo=; FullyQualifiedErrorId=NativeCommandErrorMessage; ErrorDetails=; InvocationInfo=; ScriptStackTrace=at Run-Code-Formatting-Check, F:\YMAxum\scripts\automated_code_quality.ps1: line 148
at <ScriptBlock>, F:\YMAxum\scripts\automated_code_quality.ps1: line 1182
at <ScriptBlock>, <No file>: line 1; PipelineIterationInfo=System.Object[]; PSMessageDetails=}

- **文件**：
  **消息**：@{Exception=; TargetObject=; CategoryInfo=; FullyQualifiedErrorId=NativeCommandErrorMessage; ErrorDetails=; InvocationInfo=; ScriptStackTrace=at Run-Code-Formatting-Check, F:\YMAxum\scripts\automated_code_quality.ps1: line 148
at <ScriptBlock>, F:\YMAxum\scripts\automated_code_quality.ps1: line 1182
at <ScriptBlock>, <No file>: line 1; PipelineIterationInfo=System.Object[]; PSMessageDetails=}


## 代码质量改进建议

1. **运行格式化**：执行 cargo fmt 自动格式化代码
2. **代码风格**：遵循 Rust 代码风格指南
3. **持续检查**：在 CI/CD 流程中添加代码格式化检查
4. **编辑器配置**：配置编辑器自动格式化代码
5. **团队规范**：建立团队代码风格规范


