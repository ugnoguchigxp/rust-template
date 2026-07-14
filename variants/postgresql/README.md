# PostgreSQL variant

SQLite版を基本構成として、DB accessとmigrationだけをPostgreSQL向けに差し替えたvariantです。

## Dockerで起動

```sh
make up
docker compose exec api ./target/release/rust-template-postgresql-api --seed-dev
```

ブラウザで http://localhost:5173 を開き、`admin@example.com` / `password`でログインできます。

## ローカルAPI

PostgreSQLを起動し、`DATABASE_URL`を設定してから以下を実行します。

```sh
cp api/.env.example api/.env
make migrate
make seed
make api
```

APIは`/api/health`、認証、保護API、`/api/openapi.json`をSQLite版と同じ契約で提供します。migrationはPostgreSQLの`BOOLEAN`、`BIGINT`、`ON DELETE CASCADE`を使用します。

## 検証

```sh
make test
make up
curl http://localhost:3000/api/health
make down
```
