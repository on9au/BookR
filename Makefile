env := .env
SQLX_OFFLINE ?= true
VER ?= dev

FRONTEND := frontend
BACKEND := backend
STATIC_DIR := $(BACKEND)/static

.PHONY: dev preview build docker-build docker-push clean npm-i migrate-new migrate-run migrate-reset generate-licenses

$(env):
	@echo "🔧 No .env file found, creating one..."
	cp .env.example $(env)

# --- FRONTEND ---

npm-i:
	cd $(FRONTEND) && npm install

build-client:
	cd $(FRONTEND) && npm run build
	@echo "🔨 Frontend build complete."

# --- BACKEND ---

sqlx-prepare:
ifeq ($(DATABASE_URL),)
	$(error ❌ DATABASE_URL is not set. Make sure it's defined in .env)
endif
	sqlx prepare --check -- --bin bookr

migrate-new:
ifndef name
	$(error Usage: make migrate-new name=migration_name)
endif
	cd $(BACKEND) && sqlx migrate add $(name)

migrate-run:
	cd $(BACKEND) && DATABASE_URL=$(DATABASE_URL) sqlx migrate run

migrate-reset:
	cd $(BACKEND) && DATABASE_URL=$(DATABASE_URL) sqlx migrate reset

# --- SHARED TASKS ---

generate-licenses:
	@echo "🔄 Generating licenses..."
	cargo license --json > licenses.json
	cd $(FRONTEND) && npx license-checker --json > licenses.json
	@echo "This product includes third-party software components:" > NOTICE
	@echo "" >> NOTICE
	@echo "Rust dependencies:" >> NOTICE
	cat licenses.json | jq -r '.[] | "- \(.name) \(.version) (\(.license))"' >> NOTICE
	@echo "" >> NOTICE
	@echo "JavaScript dependencies:" >> NOTICE
	cat $(FRONTEND)/licenses.json | jq -r 'to_entries | .[] | "- \(.key) \(.value.licenses)"' >> NOTICE
	mkdir -p $(STATIC_DIR)
	cp NOTICE $(STATIC_DIR)/NOTICE

# --- RUN MODES ---

dev: $(env) npm-i build-client generate-licenses
	rm -rf $(STATIC_DIR) && mkdir -p $(STATIC_DIR) && cp -r $(FRONTEND)/dist/* $(STATIC_DIR)
	cp NOTICE $(STATIC_DIR)/NOTICE
	cd $(BACKEND) && RUST_LOG=debug SQLX_OFFLINE=$(SQLX_OFFLINE) cargo run --bin bookr

preview: $(env) build-client generate-licenses
	rm -rf $(STATIC_DIR) && mkdir -p $(STATIC_DIR) && cp -r $(FRONTEND)/dist/* $(STATIC_DIR)
	cp NOTICE $(STATIC_DIR)/NOTICE
	cd $(BACKEND) && SQLX_OFFLINE=$(SQLX_OFFLINE) cargo run --release --bin bookr

build: $(env) build-client sqlx-prepare generate-licenses
	cp NOTICE $(STATIC_DIR)/NOTICE
	cd $(BACKEND) && SQLX_OFFLINE=$(SQLX_OFFLINE) cargo build --release --bin bookr

# --- CLEANUP ---

clean:
	rm -rf $(STATIC_DIR) $(FRONTEND)/dist $(FRONTEND)/node_modules $(FRONTEND)/.env.local $(FRONTEND)/.env.production.local
	cargo clean
	@echo "🧼 Cleaned up."
