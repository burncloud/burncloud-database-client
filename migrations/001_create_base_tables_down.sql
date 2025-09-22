-- 回滚基础表结构
-- 迁移版本: 001

DROP SEQUENCE IF EXISTS global_id_seq;
-- 注意：不删除schema_migrations表，因为它是迁移系统必需的