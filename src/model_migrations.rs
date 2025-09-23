// 模型管理相关的数据库迁移脚本

use crate::migration::Migration;
use burncloud_database_core::error::DatabaseResult;
use burncloud_database_core::QueryContext;
use uuid::Uuid;
use chrono::Utc;

/// 创建模型下载表的迁移
pub fn create_model_downloads_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_downloads_table".to_string(),
        version: 2,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_downloads (
                id UUID PRIMARY KEY,
                model_id UUID NOT NULL REFERENCES ai_models(id) ON DELETE CASCADE,
                download_url TEXT NOT NULL,
                status TEXT NOT NULL CHECK (status IN ('Queued', 'Downloading', 'Verifying', 'Completed', 'Failed', 'Cancelled', 'Paused')),
                progress_percent REAL NOT NULL DEFAULT 0.0 CHECK (progress_percent >= 0.0 AND progress_percent <= 100.0),
                total_bytes BIGINT NOT NULL DEFAULT 0,
                downloaded_bytes BIGINT NOT NULL DEFAULT 0,
                download_speed_bps BIGINT NOT NULL DEFAULT 0,
                started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                completed_at TIMESTAMPTZ,
                error_message TEXT,
                checksum TEXT,
                checksum_type TEXT,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS idx_model_downloads_model_id ON model_downloads(model_id);
            CREATE INDEX IF NOT EXISTS idx_model_downloads_status ON model_downloads(status);
            CREATE INDEX IF NOT EXISTS idx_model_downloads_started_at ON model_downloads(started_at);
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_downloads;".to_string(),
        applied_at: None,
    }
}

/// 创建模型验证表的迁移
pub fn create_model_validations_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_validations_table".to_string(),
        version: 3,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_validations (
                id UUID PRIMARY KEY,
                model_id UUID NOT NULL REFERENCES ai_models(id) ON DELETE CASCADE,
                validation_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                is_valid BOOLEAN NOT NULL DEFAULT FALSE,
                validation_result JSONB NOT NULL DEFAULT '{}',
                checks_performed JSONB NOT NULL DEFAULT '[]',
                errors_found JSONB NOT NULL DEFAULT '[]',
                warnings JSONB NOT NULL DEFAULT '[]',
                validator_version TEXT NOT NULL DEFAULT '1.0.0',
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS idx_model_validations_model_id ON model_validations(model_id);
            CREATE INDEX IF NOT EXISTS idx_model_validations_validation_time ON model_validations(validation_time);
            CREATE INDEX IF NOT EXISTS idx_model_validations_is_valid ON model_validations(is_valid);
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_validations;".to_string(),
        applied_at: None,
    }
}

/// 创建模型安装表的迁移
pub fn create_model_installations_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_installations_table".to_string(),
        version: 4,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_installations (
                id UUID PRIMARY KEY,
                model_id UUID NOT NULL REFERENCES ai_models(id) ON DELETE CASCADE,
                install_path TEXT NOT NULL,
                version TEXT NOT NULL,
                installed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                file_size BIGINT NOT NULL DEFAULT 0,
                checksum TEXT NOT NULL,
                installation_config JSONB NOT NULL DEFAULT '{}',
                metadata JSONB NOT NULL DEFAULT '{}',
                is_active BOOLEAN NOT NULL DEFAULT TRUE,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS idx_model_installations_model_id ON model_installations(model_id);
            CREATE INDEX IF NOT EXISTS idx_model_installations_is_active ON model_installations(is_active);
            CREATE INDEX IF NOT EXISTS idx_model_installations_installed_at ON model_installations(installed_at);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_model_installations_unique_active ON model_installations(model_id) WHERE is_active = TRUE;
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_installations;".to_string(),
        applied_at: None,
    }
}

/// 创建模型发现缓存表的迁移
pub fn create_model_discovery_cache_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_discovery_cache_table".to_string(),
        version: 5,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_discovery_cache (
                id UUID PRIMARY KEY,
                model_name TEXT NOT NULL,
                model_version TEXT NOT NULL,
                provider TEXT NOT NULL,
                model_data JSONB NOT NULL,
                last_updated TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                expiry_time TIMESTAMPTZ NOT NULL,
                is_featured BOOLEAN NOT NULL DEFAULT FALSE,
                is_verified BOOLEAN NOT NULL DEFAULT FALSE,
                download_count BIGINT NOT NULL DEFAULT 0,
                rating REAL CHECK (rating >= 0.0 AND rating <= 5.0),
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_name ON model_discovery_cache(model_name);
            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_provider ON model_discovery_cache(provider);
            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_featured ON model_discovery_cache(is_featured);
            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_verified ON model_discovery_cache(is_verified);
            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_rating ON model_discovery_cache(rating);
            CREATE INDEX IF NOT EXISTS idx_model_discovery_cache_expiry ON model_discovery_cache(expiry_time);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_model_discovery_cache_unique ON model_discovery_cache(model_name, model_version, provider);
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_discovery_cache;".to_string(),
        applied_at: None,
    }
}

/// 扩展AI模型表的迁移
pub fn extend_ai_models_table_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "extend_ai_models_table".to_string(),
        version: 6,
        up_sql: r#"
            -- 添加新字段到ai_models表
            ALTER TABLE ai_models
            ADD COLUMN IF NOT EXISTS download_count BIGINT DEFAULT 0,
            ADD COLUMN IF NOT EXISTS rating REAL CHECK (rating >= 0.0 AND rating <= 5.0),
            ADD COLUMN IF NOT EXISTS last_verified_at TIMESTAMPTZ,
            ADD COLUMN IF NOT EXISTS verification_status TEXT CHECK (verification_status IN ('pending', 'verified', 'failed', 'unknown')) DEFAULT 'unknown',
            ADD COLUMN IF NOT EXISTS discovery_source TEXT DEFAULT 'manual',
            ADD COLUMN IF NOT EXISTS license_type TEXT,
            ADD COLUMN IF NOT EXISTS repository_url TEXT,
            ADD COLUMN IF NOT EXISTS documentation_url TEXT,
            ADD COLUMN IF NOT EXISTS is_featured BOOLEAN DEFAULT FALSE,
            ADD COLUMN IF NOT EXISTS local_path TEXT,
            ADD COLUMN IF NOT EXISTS installation_instructions JSONB DEFAULT '{}',
            ADD COLUMN IF NOT EXISTS compatibility_info JSONB DEFAULT '{}';

            -- 创建新的索引
            CREATE INDEX IF NOT EXISTS idx_ai_models_rating ON ai_models(rating);
            CREATE INDEX IF NOT EXISTS idx_ai_models_verification_status ON ai_models(verification_status);
            CREATE INDEX IF NOT EXISTS idx_ai_models_featured ON ai_models(is_featured);
            CREATE INDEX IF NOT EXISTS idx_ai_models_provider ON ai_models(provider);
            CREATE INDEX IF NOT EXISTS idx_ai_models_model_type ON ai_models(model_type);
            CREATE INDEX IF NOT EXISTS idx_ai_models_size ON ai_models(size_gb);
            CREATE INDEX IF NOT EXISTS idx_ai_models_download_count ON ai_models(download_count);

            -- 全文搜索索引（如果支持）
            CREATE INDEX IF NOT EXISTS idx_ai_models_name_search ON ai_models USING gin(to_tsvector('english', name));
            CREATE INDEX IF NOT EXISTS idx_ai_models_description_search ON ai_models USING gin(to_tsvector('english', description));
        "#.to_string(),
        down_sql: r#"
            DROP INDEX IF EXISTS idx_ai_models_rating;
            DROP INDEX IF EXISTS idx_ai_models_verification_status;
            DROP INDEX IF EXISTS idx_ai_models_featured;
            DROP INDEX IF EXISTS idx_ai_models_provider;
            DROP INDEX IF EXISTS idx_ai_models_model_type;
            DROP INDEX IF EXISTS idx_ai_models_size;
            DROP INDEX IF EXISTS idx_ai_models_download_count;
            DROP INDEX IF EXISTS idx_ai_models_name_search;
            DROP INDEX IF EXISTS idx_ai_models_description_search;

            ALTER TABLE ai_models
            DROP COLUMN IF EXISTS download_count,
            DROP COLUMN IF EXISTS rating,
            DROP COLUMN IF EXISTS last_verified_at,
            DROP COLUMN IF EXISTS verification_status,
            DROP COLUMN IF EXISTS discovery_source,
            DROP COLUMN IF EXISTS license_type,
            DROP COLUMN IF EXISTS repository_url,
            DROP COLUMN IF EXISTS documentation_url,
            DROP COLUMN IF EXISTS is_featured,
            DROP COLUMN IF EXISTS local_path,
            DROP COLUMN IF EXISTS installation_instructions,
            DROP COLUMN IF EXISTS compatibility_info;
        "#.to_string(),
        applied_at: None,
    }
}

/// 创建模型搜索日志表的迁移
pub fn create_model_search_logs_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_search_logs_table".to_string(),
        version: 7,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_search_logs (
                id UUID PRIMARY KEY,
                search_query TEXT,
                search_filters JSONB NOT NULL DEFAULT '{}',
                results_count INTEGER NOT NULL DEFAULT 0,
                search_time_ms INTEGER NOT NULL DEFAULT 0,
                user_id TEXT,
                client_ip INET,
                user_agent TEXT,
                timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                session_id TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_model_search_logs_timestamp ON model_search_logs(timestamp);
            CREATE INDEX IF NOT EXISTS idx_model_search_logs_user_id ON model_search_logs(user_id);
            CREATE INDEX IF NOT EXISTS idx_model_search_logs_query ON model_search_logs USING gin(to_tsvector('english', search_query));
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_search_logs;".to_string(),
        applied_at: None,
    }
}

/// 创建模型使用统计表的迁移
pub fn create_model_usage_stats_migration() -> Migration {
    Migration {
        id: Uuid::new_v4(),
        name: "create_model_usage_stats_table".to_string(),
        version: 8,
        up_sql: r#"
            CREATE TABLE IF NOT EXISTS model_usage_stats (
                id UUID PRIMARY KEY,
                model_id UUID NOT NULL REFERENCES ai_models(id) ON DELETE CASCADE,
                date DATE NOT NULL,
                download_attempts INTEGER NOT NULL DEFAULT 0,
                successful_downloads INTEGER NOT NULL DEFAULT 0,
                failed_downloads INTEGER NOT NULL DEFAULT 0,
                validation_attempts INTEGER NOT NULL DEFAULT 0,
                successful_validations INTEGER NOT NULL DEFAULT 0,
                failed_validations INTEGER NOT NULL DEFAULT 0,
                installation_attempts INTEGER NOT NULL DEFAULT 0,
                successful_installations INTEGER NOT NULL DEFAULT 0,
                failed_installations INTEGER NOT NULL DEFAULT 0,
                usage_time_minutes INTEGER NOT NULL DEFAULT 0,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            );

            CREATE UNIQUE INDEX IF NOT EXISTS idx_model_usage_stats_unique ON model_usage_stats(model_id, date);
            CREATE INDEX IF NOT EXISTS idx_model_usage_stats_date ON model_usage_stats(date);
            CREATE INDEX IF NOT EXISTS idx_model_usage_stats_model_id ON model_usage_stats(model_id);
        "#.to_string(),
        down_sql: "DROP TABLE IF EXISTS model_usage_stats;".to_string(),
        applied_at: None,
    }
}

/// 获取所有模型管理相关的迁移
pub fn get_model_management_migrations() -> Vec<Migration> {
    vec![
        create_model_downloads_migration(),
        create_model_validations_migration(),
        create_model_installations_migration(),
        create_model_discovery_cache_migration(),
        extend_ai_models_table_migration(),
        create_model_search_logs_migration(),
        create_model_usage_stats_migration(),
    ]
}