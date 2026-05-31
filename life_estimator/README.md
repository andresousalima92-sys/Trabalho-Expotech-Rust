# Life Estimator v4 - Guia de Execução e Melhorias

Este projeto foi atualizado para incluir funcionalidades de gerenciamento de usuários e perfis de acesso (Admin e Cliente).

## 1. Requisitos
- Rust (Cargo) instalado.
- PostgreSQL rodando localmente.

## 2. Configurando o Banco de Dados
1. Crie um banco de dados chamado `life_estimator`.
2. Execute os scripts SQL na pasta `migrations/` na ordem cronológica (pelo nome do arquivo) ou use o `sqlx-cli` para rodar as migrações.
   - `20231024000000_init.sql`
   - `20231025000000_add_roles.sql`
   - `20231026000000_seed_admin.sql` (Cria o admin inicial)

## 3. Configurando o Backend
1. Ajuste o `.env` com sua `DATABASE_URL` e `JWT_SECRET`.
2. Rode o servidor:
   ```bash
   cargo run
   ```

## 4. Acessando o Projeto
Abra o navegador em: **http://127.0.0.1:8080/static/index.html**

### Perfis de Acesso:
- **Cliente**: Cadastre-se na tela inicial. Você poderá gerenciar seus registros de saúde e atualizar/excluir seu perfil no modal de usuário.
- **Administrador**:
  - **Email**: `admin@life.com`
  - **Senha**: `admin123`
  - O Admin tem acesso a um painel exclusivo (`admin.html`) para gerenciar todos os usuários do sistema.

## 5. Novas Funcionalidades Implementadas

1.  **CRUD de Usuários**: Agora é possível listar, atualizar e deletar usuários.
2.  **Perfis Diferenciados**: Separação entre Administradores e Clientes.
3.  **Segurança**: Controle de acesso baseado em roles via JWT.
4.  **Interface Admin**: Painel dedicado para gestão total do banco de usuários.
5.  **Gestão de Perfil**: Usuários podem editar seus próprios dados ou encerrar a conta.

---

## 6. Endpoints da API

### Autenticação & Usuários
- `POST /api/auth/register`: Cadastro de novo usuário.
- `POST /api/auth/login`: Login e recebimento de Token/Role.
- `GET /api/auth/users`: Listar todos os usuários (Apenas Admin).
- `PUT /api/auth/users/{id}`: Atualizar dados de um usuário (Admin ou o Próprio).
- `DELETE /api/auth/users/{id}`: Remover um usuário (Admin ou o Próprio).

### Saúde
- `POST /api/health/records`: Criar novo registro.
- `GET /api/health/records`: Listar histórico do usuário logado.
