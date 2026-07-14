# Rust Template Implementation Request

## 目的

`hono-standard` と同等の完成度を持つ、React + Rust + SQLite ベースの実用テンプレートを実装してください。

## 基本方針

- デフォルトDBは SQLite とする。
- Backend は Rust + Axum を採用する。
- DB access は SQLx を採用する。
- Frontend は React + Vite とする。
- `hono-standard` と同様に、認証、DB、セキュリティ、API契約、検証パイプラインまで含める。
- テンプレート利用者が clone 後にすぐ起動・検証できる状態を目指す。
- PostgreSQL対応は初期実装に含めず、将来の `variant/postgresql` で扱う。

## 採用技術

- Frontend: React + Vite
- Backend: Rust
- Web framework: `axum`
- Runtime: `tokio`
- Middleware: `tower`, `tower-http`
- DB: SQLite
- DB access: `sqlx`
- Migration: `sqlx migrate`
- OpenAPI: `utoipa`
- Auth: access token + refresh token
- Cookie: httpOnly cookie
- Password hashing: Argon2id
- Logging/tracing: `tracing`, `tracing-subscriber`
- Test: `cargo test`, integration test
- E2E: Playwright
- Container: Docker / docker compose

## 非目標

- PostgreSQL対応を初期実装に含めない。
- SeaORM / Diesel を使わない。
- 過剰なDDD構成にしない。
- 大きなDIコンテナを導入しない。
- OAuth/OIDCを入れない。
- 詳細なRBACを入れない。
- 管理画面を作らない。
- 複数DB抽象化を最初から作らない。
- 業務ドメイン固有の機能を入れない。

## 目標構成

```text
apps/
  web/
    React + Vite frontend

  api/
    Cargo.toml
    src/
      main.rs
      app.rs
      state.rs
      config.rs
      error.rs

      routes/
        mod.rs
        auth.rs
        health.rs
        protected.rs

      middleware/
        mod.rs
        auth.rs
        csrf.rs
        security_headers.rs
        request_logger.rs

      auth/
        mod.rs
        service.rs
        token.rs
        password.rs
        cookies.rs
        context.rs
        errors.rs

      db/
        mod.rs
        sqlite.rs
        repository.rs

      security/
        mod.rs
        headers.rs
        csrf.rs
        policy.rs

      openapi.rs

    migrations/
      0001_auth.sql
```

## 必須API

- `GET /api/health`
- `POST /api/auth/login`
- `POST /api/auth/refresh`
- `POST /api/auth/logout`
- `GET /api/auth/me`
- `GET /api/protected/profile`

## 必須機能

### 認証

- email/password login
- access token発行
- refresh token発行
- refresh token rotation
- logout時のrefresh token revoke
- inactive user拒否
- invalid login時に詳細を漏らさない
- protected route middleware

### Cookie

- access token cookie
  - `httpOnly`
  - `Secure` configurable
  - `SameSite` configurable
  - `Path=/`

- refresh token cookie
  - `httpOnly`
  - `Secure` configurable
  - `SameSite` configurable
  - `Path=/api/auth`

### DB

- SQLiteをデフォルトにする。
- local DB pathのデフォルトは `data/sqlite.db`。
- migrationで以下を作る。
  - `users`
  - `refresh_tokens`
- refresh tokenは平文保存しない。hashして保存する。
- SQLite DB fileや `data/` はgit管理しない。

### Security

- productionで弱いJWT secretを拒否する。
- productionでdev default secretを拒否する。
- `SameSite=None` かつ insecure cookieを拒否する。
- CORS allowlistを設定する。
- CSRF対策を入れる。
- CSP / security headersを入れる。
- production errorで内部エラー詳細を漏らさない。

### Frontend

- login画面
- session check
- protected page
- logout
- 401時のrefresh retry
- refresh失敗時のunauthorized処理
- API client wrapper
- OpenAPI contractに沿った型利用

## DB Schema

最低限、以下を実装してください。

```sql
CREATE TABLE users (
  id TEXT PRIMARY KEY,
  email TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  display_name TEXT NOT NULL,
  role TEXT NOT NULL DEFAULT 'member',
  is_active INTEGER NOT NULL DEFAULT 1,
  last_login_at INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE UNIQUE INDEX users_email_idx ON users(email);
CREATE INDEX users_role_idx ON users(role);
CREATE INDEX users_is_active_idx ON users(is_active);

CREATE TABLE refresh_tokens (
  id TEXT PRIMARY KEY,
  token_hash TEXT NOT NULL UNIQUE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at INTEGER NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE UNIQUE INDEX refresh_tokens_token_hash_idx ON refresh_tokens(token_hash);
CREATE INDEX refresh_tokens_user_id_idx ON refresh_tokens(user_id);
CREATE INDEX refresh_tokens_expires_at_idx ON refresh_tokens(expires_at);
```

## 設定値

`.env.example` に最低限以下を含めてください。

```env
RUST_ENV=development
HOST=127.0.0.1
PORT=3000

DATABASE_URL=sqlite:data/sqlite.db

JWT_SECRET=rust-standard-dev-jwt-secret-change-this-for-production
APP_URL=http://localhost:5173
CORS_ORIGINS=http://localhost:5173

AUTH_COOKIE_SECURE=false
AUTH_COOKIE_SAME_SITE=lax
SECURITY_HEADERS_MODE=auto
```

## 実装手順

### 1. Project Skeleton

- Rust API projectを作る。
- React + Vite frontendを作る。
- `apps/api` と `apps/web` を分ける。
- rootにMakefileまたはtask scriptを用意する。

完了条件:
- API serverが起動する。
- web dev serverが起動する。
- `GET /api/health` が通る。

### 2. Config

- env読み込みを実装する。
- default値を定義する。
- production unsafe configを拒否する。

完了条件:
- dev defaultで起動できる。
- productionで弱いJWT secretなら起動失敗する。
- `SameSite=None` かつ insecure cookieなら起動失敗する。

### 3. SQLite / Migration / SQLx

- SQLite接続を実装する。
- `sqlx migrate` を設定する。
- `migrations/0001_auth.sql` を追加する。
- repository層を作る。

完了条件:
- fresh DBにmigrationが通る。
- `sqlx migrate run` が成功する。
- DB接続テストが通る。

### 4. Auth Core

- password hashingをArgon2idで実装する。
- JWT access tokenを実装する。
- refresh token rotationを実装する。
- AuthServiceを実装する。

完了条件:
- password hash/verify testが通る。
- access token issue/verify testが通る。
- refresh token rotation testが通る。
- revoked refresh tokenが拒否される。

### 5. Axum Routes

- auth endpointsを実装する。
- protected sampleを実装する。
- error responseを統一する。
- request validationを入れる。

完了条件:
- login成功でcookieがセットされる。
- login失敗は401になる。
- refresh成功でtokenがrotationされる。
- logoutでrefresh tokenがrevokeされる。
- `/api/auth/me` がsession userを返す。
- `/api/protected/profile` は未認証で401になる。

### 6. Middleware / Security

- `require_auth`
- CORS
- CSRF
- secure headers
- request logging
- panic/error handling

完了条件:
- 許可originからcredential付きrequestが通る。
- 許可外originは拒否される。
- security headersが付与される。
- CSRF対象requestが保護される。
- production errorで内部詳細が出ない。

### 7. OpenAPI

- `utoipa` でOpenAPIを生成する。
- auth/protected/health endpointを定義する。
- frontend API clientまたは型生成に利用する。
- handler実装とOpenAPIのズレをテストする。

完了条件:
- OpenAPI schemaが生成できる。
- frontendがAPI contractを参照できる。
- 主要response schemaが実装と一致する。

### 8. Frontend

- login page
- protected page
- auth context
- API client
- refresh retry
- logout

完了条件:
- loginできる。
- protected pageでprofile APIを呼べる。
- 401時にrefreshを1回試す。
- refresh失敗時に未ログイン状態へ戻る。
- logout後はprotected APIが401になる。

### 9. Developer Experience

- README
- `.env.example`
- bootstrap command
- seed-dev command
- create-admin command
- Dockerfile
- docker compose
- generated files policy
- verify script

完了条件:
- clone後の手順だけで起動できる。
- fresh SQLite DBでmigrationできる。
- admin userを作れる。
- verify scriptが一括検証として動く。

## 推奨コマンド

プロジェクトに合わせて名前は調整してよいですが、最低限以下を用意してください。

```sh
make bootstrap
make dev
make api
make web
make db-migrate
make create-admin
make test
make test-e2e
make lint
make format
make build
make verify
```

## 検証ゲート

最終完了前に必ず以下を通してください。

```sh
make format
make lint
make test
make build
make verify
```

E2Eがある場合:

```sh
make test-e2e
```

期待結果:
- format差分なし
- lintエラーなし
- unit/integration test成功
- frontend build成功
- backend build成功
- E2E smoke成功

## E2E Smoke

最低限以下を確認してください。

1. home page表示
2. login page表示
3. admin userでlogin
4. protected page表示
5. protected API成功
6. logout
7. logout後にprotected APIが401

## 実装上の注意

- route handlerからSQLを直接呼ばない。
- auth tokenを平文でDB保存しない。
- cookie設定はconfigから決める。
- production unsafe configは起動時にfail closedにする。
- SQLite固有処理は `db/sqlite.rs` に閉じ込める。
- 将来のPostgreSQL対応を理由に、初期実装を複雑化しない。
- frontendだけの認可に頼らず、server-side middlewareで必ず保護する。
- `AuthService` は Axum の `Request` / `Response` に依存しすぎないようにする。
- `AppState` は肥大化させず、DB pool、config、serviceを明確に持つ。

## 完了条件

- `React + Rust + SQLite` のテンプレートとして起動できる。
- 認証付きサンプルが動く。
- SQLite migrationが再現可能。
- SQLxによる型付きDBアクセスが使われている。
- httpOnly cookie sessionが動く。
- refresh token rotationがDB上で確認できる。
- CORS / CSRF / security headersが実装されている。
- OpenAPI contractがある。
- READMEの手順で新規利用者が起動できる。
- `make verify` が成功する。
