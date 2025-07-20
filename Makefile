env := .env
SQLX_OFFLINE ?= true
VER ?= dev

PROJECT_ROOT := $(shell pwd)
FRONTEND := frontend
BACKEND := backend
STATIC_DIR := static
RUST_BIN := bookr

$(env):
	@echo "🔧 No .env file found, creating one..."
	cp .env.example $(env)

# --- DEV ENVIRONMENT SETUP ---

.PHONY: setup
setup: $(env)
	@echo "📦 Running full dev setup..."

	@echo "📦 Checking for Rust toolchain..."
	@if ! command -v cargo > /dev/null; then \
		echo "❌ Rust is not installed. Please install Rust from https://rustup.rs and re-run make setup."; \
		exit 1; \
	fi

	@echo "📦 Checking for Node.js..."
	@if ! command -v node > /dev/null; then \
		echo "❌ Node.js is not installed. Please install Node.js from https://nodejs.org and re-run make setup."; \
		exit 1; \
	fi

	@echo "📦 Verifying Node.js Version..."
	@NODE_VERSION=$$(node -v | cut -c 2-); \
	if [ "$$NODE_VERSION" != "$$(cat $(FRONTEND)/.nvmrc)" ]; then \
		echo "❌ Node.js version mismatch. Please use the version specified in .nvmrc: $$(cat $(FRONTEND)/.nvmrc)"; \
		exit 1; \
	fi

	@echo "📦 Checking for docker..."
	@if ! command -v docker > /dev/null; then \
		echo "❌ Docker is not installed. Please install Docker from https://docs.docker.com/get-docker/ and re-run make setup."; \
		exit 1; \
	fi

	@echo "📁 Installing frontend dependencies..."
	cd $(FRONTEND) && npm install

	@echo "🔍 Checking for sqlx-cli..."
	@if ! command -v sqlx > /dev/null; then \
		echo "📦 Installing sqlx-cli..."; \
		cargo install sqlx-cli --no-default-features --features rustls,sqlite,postgres; \
	else \
		echo "✅ sqlx already installed."; \
	fi

	@echo "🔍 Checking for jq..."
	@if ! command -v jq > /dev/null; then \
		echo "📦 jq not found. Attempting to install..."; \
		if [ "$$(uname)" = "Darwin" ]; then \
			if ! command -v brew > /dev/null; then \
				echo "❌ Homebrew is not installed. Please install it from https://brew.sh/"; \
				exit 1; \
			else \
				brew install jq; \
			fi; \
		else \
			if command -v apt > /dev/null; then sudo apt install -y jq; \
			elif command -v dnf > /dev/null; then sudo dnf install -y jq; \
			elif command -v yum > /dev/null; then sudo yum install -y jq; \
			elif command -v pacman > /dev/null; then sudo pacman -S --noconfirm jq; \
			else echo "❌ Unsupported package manager. Please install jq manually."; exit 1; fi; \
		fi \
	else \
		echo "✅ jq already installed."; \
	fi

	@echo "🔍 Checking for license-checker..."
	@if ! command -v license-checker > /dev/null; then \
		echo "📦 Installing license-checker globally..."; \
		npm install -g license-checker; \
	else \
		echo "✅ license-checker already installed."; \
	fi

	@echo "🔍 Checking for concurrently..."
	@if ! command -v concurrently > /dev/null; then \
		echo "📦 Installing concurrently globally..."; \
		npm install -g concurrently; \
	else \
		echo "✅ concurrently already installed."; \
	fi

	@echo "🔍 Checking for cargo-license..."
	@if ! command -v cargo-license > /dev/null; then \
		echo "📦 Installing cargo-license..."; \
		cargo install cargo-license; \
	else \
		echo "✅ cargo-license already installed."; \
	fi

	@echo "🔍 Checking for cargo-watch..."
	@if ! command -v cargo-watch > /dev/null; then \
		echo "📦 Installing cargo-watch..."; \
		cargo install cargo-watch; \
	else \
		echo "✅ cargo-watch already installed."; \
	fi

	@echo "🐳 Starting up dev database via docker compose..."
	@if [ -f docker-compose.yml ]; then \
		docker compose up -d; \
		echo "✅ Docker containers started."; \
	else \
		echo "ℹ️  No docker-compose.yml found, skipping Docker startup."; \
	fi

	@echo "🔧 Setting up database..."
	echo "📦 Running database migrations..."; \
	cd $(BACKEND) && sqlx migrate run; \

	@echo "✅ Setup complete. You can now run 'make dev'."

# --- FRONTEND ---

.PHONY: npm-i
npm-i:
	cd $(FRONTEND) && npm install

.PHONY: build-client
build-client:
	cd $(FRONTEND) && npm run build
	@echo "🔨 Frontend build complete."

# --- BACKEND ---

.PHONY: export-openapi
export-openapi:
	@echo "📦 Exporting OpenAPI schema..."
	cd $(BACKEND) && cargo run --bin export-openapi > openapi.json

.PHONY: watch-types
watch-types:
	cd $(BACKEND) && cargo watch -i openapi.json -s 'cd $(PROJECT_ROOT) && make generate-types'

.PHONY: sqlx-setup
sqlx-prepare:
ifeq ($(DATABASE_URL),)
	$(error ❌ DATABASE_URL is not set. Make sure it's defined in .env)
endif
	sqlx prepare --check -- --bin $(RUST_BIN)

.PHONY: migrate-new
migrate-new:
ifndef name
	$(error Usage: make migrate-new name=migration_name)
endif
	cd $(BACKEND) && sqlx migrate add $(name)

.PHONY: migrate-run
migrate-run:
	cd $(BACKEND) && sqlx migrate run

.PHONY: migrate-reset
migrate-revert:
	cd $(BACKEND) && sqlx migrate revert

.PHONY: dev-seed 
dev-seed:
	@echo "📦 Seeding database..."
	cd $(BACKEND) && cargo run --bin dev-seed 
	@echo "✅ Database seeded."

# --- SHARED TASKS ---

.PHONY: generate-licenses
generate-licenses:
	@echo "📝 Generating LICENSES/NOTICE file..."

	# Generate Rust licenses
	@echo "🔄 Generating Rust license information..."
	cargo license --json > licenses.json

	# Generate JavaScript licenses
	@echo "🔄 Generating JavaScript license information..."
	cd $(FRONTEND) && license-checker --json > licenses.json

	# Combine Rust and JS licenses into a NOTICE file
	@echo "🔄 Combining Rust and JavaScript licenses into NOTICE..."
	@echo "This product includes third-party software components:" > NOTICE
	@echo "" >> NOTICE

	# Update this query based on actual JSON structure
	@echo "Rust dependencies:" >> NOTICE
	@cat licenses.json | jq -r '.[] | "- \(.name) \(.version) (\(.license))"' >> NOTICE
	@echo "" >> NOTICE

	# Update this query based on actual JSON structure
	@echo "JavaScript dependencies:" >> NOTICE
	@cat $(FRONTEND)/licenses.json | jq -r 'to_entries | .[] | "- \(.key) \(.value.licenses)"' >> NOTICE

	@echo "✅ NOTICE file generated!"

	# Now copy it to `static/NOTICE`
	@echo "📦 Copying NOTICE file to static directory..."
	mkdir -p $(STATIC_DIR)
	cp NOTICE $(STATIC_DIR)/NOTICE
	@echo "✅ NOTICE file copied to static directory!"
	@echo "📝 LICENSES/NOTICE file generation completed!"

.PHONY: generate-types
generate-types: export-openapi
	@echo "🔧 Generating TypeScript types from OpenAPI..."
	npx openapi-typescript $(BACKEND)/openapi.json --output $(FRONTEND)/src/types/api.d.ts

# --- RUN MODES ---

.PHONY: dev
dev: $(env) npm-i generate-licenses generate-types dev-seed 
	concurrently -k \
		"cd $(FRONTEND) && npm run dev" \
		"cd $(BACKEND) && cargo watch -i openapi.json -x 'run --bin $(RUST_BIN)'" \
		"make watch-types"

.PHONY: preview
preview: $(env) build-client generate-licenses generate-types dev-seed
	rm -rf $(STATIC_DIR) && mkdir -p $(STATIC_DIR) && cp -r $(FRONTEND)/dist/* $(STATIC_DIR)
	cp NOTICE $(STATIC_DIR)/NOTICE
	concurrently -k \
		"cd $(FRONTEND) && npm run preview" \
		"cd $(BACKEND) && cargo run --release --bin $(RUST_BIN)"

.PHONY: build
build: $(env) build-client sqlx-prepare generate-licenses generate-types
	cp NOTICE $(STATIC_DIR)/NOTICE
	cd $(BACKEND) && cargo build --release --bin $(RUST_BIN)

# --- TESTS ---

.PHONY: test
test: $(env)
	@echo "🔍 Running tests..."
	cd $(BACKEND) && cargo test --all-features

# --- CLEANUP ---

.PHONY: clean
clean:
	rm -rf $(STATIC_DIR) $(FRONTEND)/dist $(FRONTEND)/node_modules $(FRONTEND)/.env.local $(FRONTEND)/.env.production.local
	cargo clean
	@echo "🧼 Cleaned up."
