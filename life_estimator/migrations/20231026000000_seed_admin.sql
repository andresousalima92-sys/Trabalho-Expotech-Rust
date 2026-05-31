-- Inserir um administrador padrão (senha: admin123)
-- Hash bcrypt válido gerado para 'admin123'
INSERT INTO users (name, email, password_hash, role) 
VALUES ('Administrador', 'admin@life.com', '$2b$12$vzLRMRb5VFy8LaGc5ccU2uPaZY1dg1bkYao3ayJZ6HNztvgk7bFci', 'admin')
ON CONFLICT (email) DO NOTHING;
