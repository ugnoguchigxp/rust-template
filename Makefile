.PHONY: bootstrap dev api web db-migrate create-admin test lint format build verify
bootstrap:
	corepack enable 2>/dev/null || true
	cd apps/web && npm ci
	$(MAKE) db-migrate
dev:
	@echo "Run 'make api' and 'make web' in separate terminals"
api:
	cargo run --locked -p rust-template-api
web:
	cd apps/web && npm run dev
api-types:
	cd apps/web && npm run generate:api
db-migrate:
	cargo run --locked -p rust-template-api -- --migrate-only
create-admin:
	ADMIN_EMAIL="$${ADMIN_EMAIL:?set ADMIN_EMAIL}" ADMIN_PASSWORD="$${ADMIN_PASSWORD:?set ADMIN_PASSWORD}" cargo run --locked -p rust-template-api -- --create-admin
seed-dev:
	cargo run --locked -p rust-template-api -- --seed-dev
test:
	cargo test --workspace --locked
lint:
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cd apps/web && npm run build
format:
	cargo fmt --all
build:
	cargo build --workspace --release --locked
	cd apps/web && npm run build
verify:
	bash scripts/verify.sh
test-e2e:
	cd apps/web && npx playwright test
