// 扩展的AI模型管理Repository - 支持发现、下载、验证功能

use crate::{BaseRepository, QueryExecutor, QueryContext, QueryOptions};
use burncloud_database_core::error::DatabaseResult;
use burncloud_database_core::models::*;
use burncloud_database_core::error::DatabaseError;
use async_trait::async_trait;
use std::sync::Arc;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

/// 扩展的AI模型Repository，包含发现、下载、验证功能
pub struct ExtendedAiModelRepository {
    pub base: BaseRepository<AiModel>,
    pub downloads: BaseRepository<ModelDownload>,
    pub validations: BaseRepository<ModelValidation>,
    pub installations: BaseRepository<ModelInstallRecord>,
}

/// 模型下载记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDownload {
    pub id: Uuid,
    pub model_id: Uuid,
    pub download_url: String,
    pub status: DownloadStatus,
    pub progress_percent: f32,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub download_speed_bps: u64,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub checksum: Option<String>,
    pub checksum_type: Option<String>,
}

/// 下载状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Verifying,
    Completed,
    Failed,
    Cancelled,
    Paused,
}

/// 模型验证记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelValidation {
    pub id: Uuid,
    pub model_id: Uuid,
    pub validation_time: DateTime<Utc>,
    pub is_valid: bool,
    pub validation_result: String, // JSON格式的验证结果
    pub checks_performed: String,  // JSON格式的检查项目
    pub errors_found: String,      // JSON格式的错误列表
    pub warnings: String,          // JSON格式的警告列表
    pub validator_version: String,
}

/// 模型安装记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInstallRecord {
    pub id: Uuid,
    pub model_id: Uuid,
    pub install_path: String,
    pub version: String,
    pub installed_at: DateTime<Utc>,
    pub file_size: u64,
    pub checksum: String,
    pub installation_config: String, // JSON格式的安装配置
    pub metadata: String,            // JSON格式的安装元数据
    pub is_active: bool,
}

/// 模型搜索过滤器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSearchFilter {
    pub query: Option<String>,
    pub model_type: Option<ModelType>,
    pub provider: Option<String>,
    pub status: Option<ModelStatus>,
    pub min_size_gb: Option<f64>,
    pub max_size_gb: Option<f64>,
    pub tags: Option<Vec<String>>,
    pub capabilities: Option<Vec<String>>,
    pub installed_only: bool,
    pub available_only: bool,
}

/// 模型统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatistics {
    pub total_models: u64,
    pub installed_models: u64,
    pub downloading_models: u64,
    pub failed_models: u64,
    pub models_by_type: std::collections::HashMap<String, u64>,
    pub models_by_provider: std::collections::HashMap<String, u64>,
    pub total_size_gb: f64,
    pub average_size_gb: f64,
}

impl ExtendedAiModelRepository {
    pub fn new(query_executor: Box<dyn QueryExecutor>) -> Self {
        let base_executor1 = query_executor;
        let base_executor2 = Box::new(MockQueryExecutor); // 实际实现中需要克隆执行器
        let base_executor3 = Box::new(MockQueryExecutor);
        let base_executor4 = Box::new(MockQueryExecutor);

        Self {
            base: BaseRepository::new(base_executor1, "ai_models".to_string()),
            downloads: BaseRepository::new(base_executor2, "model_downloads".to_string()),
            validations: BaseRepository::new(base_executor3, "model_validations".to_string()),
            installations: BaseRepository::new(base_executor4, "model_installations".to_string()),
        }
    }

    /// 高级搜索模型
    pub async fn advanced_search(
        &self,
        filter: ModelSearchFilter,
        page: u32,
        page_size: u32,
        context: &QueryContext,
    ) -> DatabaseResult<Vec<AiModel>> {
        let mut conditions = Vec::new();
        let mut params: Vec<Box<dyn burncloud_database_core::QueryParam>> = Vec::new();
        let mut param_index = 1;

        // 构建查询条件
        if let Some(query) = &filter.query {
            conditions.push(format!("(name ILIKE ${} OR description ILIKE ${})", param_index, param_index + 1));
            let search_pattern = format!("%{}%", query);
            params.push(Box::new(burncloud_database_impl::StringParam(search_pattern.clone())));
            params.push(Box::new(burncloud_database_impl::StringParam(search_pattern)));
            param_index += 2;
        }

        if let Some(model_type) = &filter.model_type {
            conditions.push(format!("model_type = ${}", param_index));
            let type_str = serde_json::to_string(model_type)
                .map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            params.push(Box::new(burncloud_database_impl::StringParam(type_str)));
            param_index += 1;
        }

        if let Some(provider) = &filter.provider {
            conditions.push(format!("provider = ${}", param_index));
            params.push(Box::new(burncloud_database_impl::StringParam(provider.clone())));
            param_index += 1;
        }

        if let Some(status) = &filter.status {
            conditions.push(format!("status = ${}", param_index));
            let status_str = serde_json::to_string(status)
                .map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            params.push(Box::new(burncloud_database_impl::StringParam(status_str)));
            param_index += 1;
        }

        if let Some(min_size) = filter.min_size_gb {
            conditions.push(format!("size_gb >= ${}", param_index));
            params.push(Box::new(burncloud_database_impl::F64Param(min_size)));
            param_index += 1;
        }

        if let Some(max_size) = filter.max_size_gb {
            conditions.push(format!("size_gb <= ${}", param_index));
            params.push(Box::new(burncloud_database_impl::F64Param(max_size)));
            param_index += 1;
        }

        if filter.installed_only {
            conditions.push("id IN (SELECT model_id FROM model_installations WHERE is_active = true)".to_string());
        }

        if filter.available_only {
            conditions.push("status IN ('Available', 'Downloaded')".to_string());
        }

        // 构建查询
        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let offset = (page - 1) * page_size;
        let query = format!(
            "SELECT * FROM ai_models {} ORDER BY created_at DESC LIMIT {} OFFSET {}",
            where_clause, page_size, offset
        );

        let param_refs: Vec<&dyn burncloud_database_core::QueryParam> =
            params.iter().map(|p| p.as_ref()).collect();

        let result = self.base.query_executor.execute_query(&query, &param_refs, context).await?;

        let mut models = Vec::new();
        for row in result.rows {
            let model: AiModel = serde_json::from_value(serde_json::Value::Object(
                row.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
            )).map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            models.push(model);
        }

        Ok(models)
    }

    /// 创建下载记录
    pub async fn create_download_record(
        &self,
        download: ModelDownload,
        context: &QueryContext,
    ) -> DatabaseResult<ModelDownload> {
        self.downloads.create(&download, context).await
    }

    /// 更新下载进度
    pub async fn update_download_progress(
        &self,
        download_id: Uuid,
        progress_percent: f32,
        downloaded_bytes: u64,
        download_speed_bps: u64,
        context: &QueryContext,
    ) -> DatabaseResult<()> {
        let query = "UPDATE model_downloads SET progress_percent = $1, downloaded_bytes = $2, download_speed_bps = $3 WHERE id = $4";
        let progress_param = burncloud_database_impl::F64Param(progress_percent as f64);
        let bytes_param = burncloud_database_impl::I64Param(downloaded_bytes as i64);
        let speed_param = burncloud_database_impl::I64Param(download_speed_bps as i64);
        let id_param = burncloud_database_impl::StringParam(download_id.to_string());
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![&progress_param, &bytes_param, &speed_param, &id_param];

        self.downloads.query_executor.execute_query(query, &params, context).await?;
        Ok(())
    }

    /// 完成下载
    pub async fn complete_download(
        &self,
        download_id: Uuid,
        status: DownloadStatus,
        checksum: Option<String>,
        error_message: Option<String>,
        context: &QueryContext,
    ) -> DatabaseResult<()> {
        let status_str = serde_json::to_string(&status)
            .map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
        let completed_at = Utc::now();

        let query = "UPDATE model_downloads SET status = $1, completed_at = $2, checksum = $3, error_message = $4 WHERE id = $5";
        let status_param = burncloud_database_impl::StringParam(status_str);
        let time_param = burncloud_database_impl::StringParam(completed_at.to_rfc3339());
        let checksum_param = burncloud_database_impl::StringParam(checksum.unwrap_or_default());
        let error_param = burncloud_database_impl::StringParam(error_message.unwrap_or_default());
        let id_param = burncloud_database_impl::StringParam(download_id.to_string());
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![&status_param, &time_param, &checksum_param, &error_param, &id_param];

        self.downloads.query_executor.execute_query(query, &params, context).await?;
        Ok(())
    }

    /// 获取活动下载
    pub async fn get_active_downloads(&self, context: &QueryContext) -> DatabaseResult<Vec<ModelDownload>> {
        let query = "SELECT * FROM model_downloads WHERE status IN ('Queued', 'Downloading', 'Verifying') ORDER BY started_at ASC";
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![];

        let result = self.downloads.query_executor.execute_query(query, &params, context).await?;

        let mut downloads = Vec::new();
        for row in result.rows {
            let download: ModelDownload = serde_json::from_value(serde_json::Value::Object(
                row.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
            )).map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            downloads.push(download);
        }

        Ok(downloads)
    }

    /// 创建验证记录
    pub async fn create_validation_record(
        &self,
        validation: ModelValidation,
        context: &QueryContext,
    ) -> DatabaseResult<ModelValidation> {
        self.validations.create(&validation, context).await
    }

    /// 获取模型的最新验证结果
    pub async fn get_latest_validation(
        &self,
        model_id: Uuid,
        context: &QueryContext,
    ) -> DatabaseResult<Option<ModelValidation>> {
        let query = "SELECT * FROM model_validations WHERE model_id = $1 ORDER BY validation_time DESC LIMIT 1";
        let model_param = burncloud_database_impl::StringParam(model_id.to_string());
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![&model_param];

        let result = self.validations.query_executor.execute_query(query, &params, context).await?;

        if result.rows.is_empty() {
            Ok(None)
        } else {
            let validation: ModelValidation = serde_json::from_value(serde_json::Value::Object(
                result.rows[0].iter().map(|(k, v)| (k.clone(), v.clone())).collect()
            )).map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            Ok(Some(validation))
        }
    }

    /// 创建安装记录
    pub async fn create_installation_record(
        &self,
        installation: ModelInstallRecord,
        context: &QueryContext,
    ) -> DatabaseResult<ModelInstallRecord> {
        self.installations.create(&installation, context).await
    }

    /// 获取已安装的模型
    pub async fn get_installed_models(&self, context: &QueryContext) -> DatabaseResult<Vec<ModelInstallRecord>> {
        let query = "SELECT * FROM model_installations WHERE is_active = true ORDER BY installed_at DESC";
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![];

        let result = self.installations.query_executor.execute_query(query, &params, context).await?;

        let mut installations = Vec::new();
        for row in result.rows {
            let installation: ModelInstallRecord = serde_json::from_value(serde_json::Value::Object(
                row.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
            )).map_err(|e| DatabaseError::SerializationError(e.to_string()))?;
            installations.push(installation);
        }

        Ok(installations)
    }

    /// 卸载模型
    pub async fn uninstall_model(
        &self,
        model_id: Uuid,
        context: &QueryContext,
    ) -> DatabaseResult<()> {
        let query = "UPDATE model_installations SET is_active = false WHERE model_id = $1";
        let model_param = burncloud_database_impl::StringParam(model_id.to_string());
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![&model_param];

        self.installations.query_executor.execute_query(query, &params, context).await?;
        Ok(())
    }

    /// 获取模型统计信息
    pub async fn get_model_statistics(&self, context: &QueryContext) -> DatabaseResult<ModelStatistics> {
        // 获取总数
        let total_query = "SELECT COUNT(*) as count FROM ai_models";
        let total_result = self.base.query_executor.execute_query(total_query, &[], context).await?;
        let total_models = total_result.rows.first()
            .and_then(|row| row.get("count"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        // 获取已安装数量
        let installed_query = "SELECT COUNT(*) as count FROM model_installations WHERE is_active = true";
        let installed_result = self.installations.query_executor.execute_query(installed_query, &[], context).await?;
        let installed_models = installed_result.rows.first()
            .and_then(|row| row.get("count"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        // 获取下载中数量
        let downloading_query = "SELECT COUNT(*) as count FROM model_downloads WHERE status = 'Downloading'";
        let downloading_result = self.downloads.query_executor.execute_query(downloading_query, &[], context).await?;
        let downloading_models = downloading_result.rows.first()
            .and_then(|row| row.get("count"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        // 获取失败数量
        let failed_query = "SELECT COUNT(*) as count FROM model_downloads WHERE status = 'Failed'";
        let failed_result = self.downloads.query_executor.execute_query(failed_query, &[], context).await?;
        let failed_models = failed_result.rows.first()
            .and_then(|row| row.get("count"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        // 计算平均大小
        let size_query = "SELECT AVG(size_gb) as avg_size, SUM(size_gb) as total_size FROM ai_models";
        let size_result = self.base.query_executor.execute_query(size_query, &[], context).await?;
        let (average_size_gb, total_size_gb) = if let Some(row) = size_result.rows.first() {
            let avg = row.get("avg_size").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let total = row.get("total_size").and_then(|v| v.as_f64()).unwrap_or(0.0);
            (avg, total)
        } else {
            (0.0, 0.0)
        };

        Ok(ModelStatistics {
            total_models,
            installed_models,
            downloading_models,
            failed_models,
            models_by_type: std::collections::HashMap::new(), // 简化实现
            models_by_provider: std::collections::HashMap::new(), // 简化实现
            total_size_gb,
            average_size_gb,
        })
    }

    /// 清理旧的下载记录
    pub async fn cleanup_old_downloads(
        &self,
        older_than_days: u32,
        context: &QueryContext,
    ) -> DatabaseResult<u64> {
        let cutoff_time = Utc::now() - chrono::Duration::days(older_than_days as i64);
        let query = "DELETE FROM model_downloads WHERE completed_at < $1 AND status IN ('Completed', 'Failed', 'Cancelled')";
        let time_param = burncloud_database_impl::StringParam(cutoff_time.to_rfc3339());
        let params: Vec<&dyn burncloud_database_core::QueryParam> = vec![&time_param];

        let result = self.downloads.query_executor.execute_query(query, &params, context).await?;
        Ok(result.rows_affected)
    }
}

// 模拟查询执行器用于演示
struct MockQueryExecutor;

#[async_trait]
impl QueryExecutor for MockQueryExecutor {
    async fn execute_query(
        &self,
        _query: &str,
        _params: &[&dyn burncloud_database_core::QueryParam],
        _context: &QueryContext,
    ) -> DatabaseResult<burncloud_database_core::QueryResult> {
        Ok(burncloud_database_core::QueryResult {
            rows: vec![],
            rows_affected: 0,
        })
    }
}

impl Default for ModelSearchFilter {
    fn default() -> Self {
        Self {
            query: None,
            model_type: None,
            provider: None,
            status: None,
            min_size_gb: None,
            max_size_gb: None,
            tags: None,
            capabilities: None,
            installed_only: false,
            available_only: false,
        }
    }
}