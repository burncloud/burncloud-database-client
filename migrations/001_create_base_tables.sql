-- 创建基础表结构
-- 迁移版本: 001

-- 创建迁移记录表
CREATE TABLE IF NOT EXISTS schema_migrations (
    version VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    applied_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    checksum VARCHAR(255) NOT NULL
);

-- 创建基础序列
CREATE SEQUENCE IF NOT EXISTS global_id_seq START 1;