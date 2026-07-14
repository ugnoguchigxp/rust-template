# Rust Standard Template

React + Vite、Rust + Axum、SQLx + SQLiteを組み合わせた認証付きテンプレートです。初期実装はSQLiteに限定し、DB抽象化は行いません。

## 起動

```sh
cp .env.example .env
make bootstrap
make seed-dev
make api   # 別ターミナル
make web   # 別ターミナル
```

ブラウザで http://localhost:5173 を開き、開発時は`admin@example.com` / `password`でログインできます。productionで管理者を作成する場合は、固定資格情報を使わず、`ADMIN_EMAIL`と12文字以上の`ADMIN_PASSWORD`を設定して`make create-admin`を実行します。

OpenAPIからフロントエンド型を更新する場合は、APIを起動した状態で`make api-types`を実行します。

APIは`GET /api/health`、認証（login/refresh/logout/me）、保護された`/api/protected/profile`、`/api/openapi.json`を提供します。refresh tokenはSHA-256 hashのみをSQLiteに保存し、rotation時に旧tokenを削除します。フロントエンド型は`make api-types`でOpenAPIから再生成できます。

## 設定と安全策

`.env.example`に必要な設定があります。productionでは32文字未満または開発用JWT secretを拒否し、`SameSite=None`にはSecure cookieを要求します。CORS allowlist、すべてのstate-changing requestに対するCSRF（Origin/Refererのallowlist完全一致）、httpOnly cookie、CSP等のsecurity headersを有効にしています。

## 検証

```sh
make format
make lint
make test
make build
make verify
```

fresh SQLite DBへのmigrationはAPI起動時に自動適用され、`make db-migrate`でも確認できます。Docker利用時は`.env`を用意して`docker compose up --build`を実行してください。
