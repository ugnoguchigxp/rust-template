.PHONY: up down api web migrate seed test
up:
	docker compose up --build -d
down:
	docker compose down
api:
	cargo run --locked -p rust-template-postgresql-api
web:
	cd ../../apps/web && npm run dev
migrate:
	cargo run --locked -p rust-template-postgresql-api -- --migrate-only
seed:
	cargo run --locked -p rust-template-postgresql-api -- --seed-dev
test:
	cargo test --locked -p rust-template-postgresql-api
