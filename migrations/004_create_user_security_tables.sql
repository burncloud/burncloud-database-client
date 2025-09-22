-- 创建用户设置和安全相关表
-- 迁移版本: 004

-- 用户设置表
CREATE TABLE user_settings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL UNIQUE,
    theme VARCHAR(20) NOT NULL DEFAULT 'dark',
    language VARCHAR(10) NOT NULL DEFAULT 'zh-CN',
    font_size VARCHAR(20) NOT NULL DEFAULT 'medium',
    auto_refresh_interval INTEGER NOT NULL DEFAULT 30,
    notifications_enabled BOOLEAN NOT NULL DEFAULT true,
    notification_types JSONB DEFAULT '[]'::jsonb,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- 安全配置表
CREATE TABLE security_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    api_keys JSONB NOT NULL DEFAULT '[]'::jsonb,
    rate_limiting JSONB NOT NULL DEFAULT '{}'::jsonb,
    access_control JSONB NOT NULL DEFAULT '{}'::jsonb,
    firewall_rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- API密钥表
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    key_hash VARCHAR(255) NOT NULL UNIQUE,
    permissions JSONB NOT NULL DEFAULT '[]'::jsonb,
    rate_limit INTEGER,
    expires_at TIMESTAMP WITH TIME ZONE,
    last_used_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    is_active BOOLEAN NOT NULL DEFAULT true
);

-- 防火墙规则表
CREATE TABLE firewall_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    rule_type VARCHAR(20) NOT NULL,
    source_ip INET,
    destination_port INTEGER,
    protocol VARCHAR(10) NOT NULL,
    action VARCHAR(20) NOT NULL,
    is_enabled BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- 为用户设置和安全配置添加更新时间触发器
CREATE TRIGGER update_user_settings_updated_at BEFORE UPDATE ON user_settings
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_security_configs_updated_at BEFORE UPDATE ON security_configs
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();