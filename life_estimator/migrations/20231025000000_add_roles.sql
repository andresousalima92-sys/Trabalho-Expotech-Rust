-- Adicionar coluna role para diferenciar Admin de Cliente
ALTER TABLE users ADD COLUMN role VARCHAR(20) NOT NULL DEFAULT 'client';

-- Criar um índice para o campo role
CREATE INDEX idx_users_role ON users(role);
