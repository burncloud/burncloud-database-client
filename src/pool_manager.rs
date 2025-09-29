use sqlx::SqlitePool;

/// SQLite 连接池管理器
pub struct SqlitePoolManager {
    pool: Option<SqlitePool>,
    database_url: String,
}

impl SqlitePoolManager {
    /// 创建新的 SQLite 连接池管理器
    pub fn new(database_url: String) -> Self {
        Self {
            pool: None,
            database_url,
        }
    }

    /// 初始化连接池
    pub async fn initialize(&mut self) -> Result<(), sqlx::Error> {
        if self.pool.is_none() {
            let pool = SqlitePool::connect(&self.database_url).await?;
            self.pool = Some(pool);
        }
        Ok(())
    }

    /// 获取连接池
    pub fn get_pool(&self) -> Result<SqlitePool, DatabasePoolError> {
        self.pool.clone().ok_or(DatabasePoolError::PoolNotInitialized)
    }

    /// 关闭连接池
    pub async fn close(&mut self) {
        if let Some(pool) = self.pool.take() {
            pool.close().await;
        }
    }

    /// 检查连接池健康状态
    pub async fn health_check(&self) -> Result<PoolHealth, DatabasePoolError> {
        let pool = self.get_pool()?;

        let start_time = std::time::Instant::now();

        // 执行简单查询测试连接
        let result = sqlx::query("SELECT 1")
            .fetch_one(&pool)
            .await;

        let response_time = start_time.elapsed();

        match result {
            Ok(_) => Ok(PoolHealth {
                is_healthy: true,
                response_time_ms: response_time.as_millis() as u64,
                active_connections: pool.num_idle(),
                total_connections: pool.size(),
            }),
            Err(_e) => Ok(PoolHealth {
                is_healthy: false,
                response_time_ms: response_time.as_millis() as u64,
                active_connections: 0,
                total_connections: 0,
            }),
        }
    }
}

/// 连接池健康状态
#[derive(Debug, Clone)]
pub struct PoolHealth {
    pub is_healthy: bool,
    pub response_time_ms: u64,
    pub active_connections: u32,
    pub total_connections: u32,
}

/// 连接池错误类型
#[derive(Debug, thiserror::Error)]
pub enum DatabasePoolError {
    #[error("Pool not initialized")]
    PoolNotInitialized,

    #[error("SQLx error: {0}")]
    SqlxError(#[from] sqlx::Error),

    #[error("Pool configuration error: {0}")]
    ConfigurationError(String),
}

/// 数据库连接池特征
#[async_trait::async_trait]
pub trait DatabasePoolTrait: Send + Sync {
    type Pool;
    type Error: std::error::Error + Send + Sync + 'static;

    /// 获取连接池
    async fn get_pool(&self) -> Result<Self::Pool, Self::Error>;

    /// 初始化连接池
    async fn initialize(&mut self) -> Result<(), Self::Error>;

    /// 健康检查
    async fn health_check(&self) -> Result<PoolHealth, Self::Error>;

    /// 关闭连接池
    async fn close(&mut self) -> Result<(), Self::Error>;
}

#[async_trait::async_trait]
impl DatabasePoolTrait for SqlitePoolManager {
    type Pool = SqlitePool;
    type Error = DatabasePoolError;

    async fn get_pool(&self) -> Result<Self::Pool, Self::Error> {
        self.get_pool()
    }

    async fn initialize(&mut self) -> Result<(), Self::Error> {
        self.initialize().await?;
        Ok(())
    }

    async fn health_check(&self) -> Result<PoolHealth, Self::Error> {
        self.health_check().await
    }

    async fn close(&mut self) -> Result<(), Self::Error> {
        self.close().await;
        Ok(())
    }
}

/// 连接池工厂
pub struct PoolFactory;

impl PoolFactory {
    /// 创建 SQLite 连接池管理器
    pub fn create_sqlite_pool(database_url: String) -> SqlitePoolManager {
        SqlitePoolManager::new(database_url)
    }
}