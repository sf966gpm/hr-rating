.PHONY: up up-dev down migrate seed backup restore key database-command backup-run restore-run

COMPOSE ?= docker compose -p lrust-prod -f prod-compose.yaml

up: .env
	$(COMPOSE) build app
	$(MAKE) key KEY_COMMAND='$(COMPOSE) run --rm --no-deps -e APP_ENV=local -v "$(CURDIR)/.env:/app/.env" app lrust'
	$(COMPOSE) up -d --wait postgres
	$(COMPOSE) run --rm --no-deps app lrust migrate --force
	$(COMPOSE) run --rm --no-deps app lrust db:seed criteria --force
	$(COMPOSE) up -d --wait --remove-orphans

up-dev: .env
	docker compose build app
	$(MAKE) key KEY_COMMAND='docker compose run --rm --no-deps app cargo run --locked --'
	$(MAKE) node_modules/.compose-installed
	docker compose up -d --wait postgres
	docker compose run --rm --no-deps app cargo run --locked -- migrate
	docker compose run --rm --no-deps app cargo run --locked -- db:seed criteria
	docker compose up -d --wait

key: .env
	@if ! grep -Eq '^APP_KEY=.+$$' .env || grep -Eq '^APP_KEY=(""|\x27\x27|[[:space:]]*)$$' .env; then \
		$(KEY_COMMAND) key:generate; \
	fi

.env:
	cp -n .env.example .env

node_modules/.compose-installed: package.json package-lock.json
	docker compose stop app
	docker compose run --rm --no-deps app npm ci
	touch $@

migrate:
	@$(MAKE) app-command COMMAND='migrate --force'

seed:
	@$(MAKE) app-command COMMAND='db:seed criteria --force'

.PHONY: app-command
app-command:
	@set -eu; \
		dev=$$(docker compose ps --status running -q app); \
		prod=$$(docker compose -p lrust-prod -f prod-compose.yaml ps --status running -q app); \
		if [ -n "$$dev" ] && [ -n "$$prod" ]; then \
			echo 'Запущены оба режима. Остановите один из них.' >&2; exit 1; \
		elif [ -n "$$dev" ]; then \
			docker compose exec -T app cargo run --locked -- $(COMMAND); \
		elif [ -n "$$prod" ]; then \
			docker compose -p lrust-prod -f prod-compose.yaml exec -T app lrust $(COMMAND); \
		else \
			echo 'Приложение не запущено. Выполните make up или make up-dev.' >&2; exit 1; \
		fi

database-command:
	@set -eu; \
		dev=$$(docker compose ps --status running -q postgres); \
		prod=$$(docker compose -p lrust-prod -f prod-compose.yaml ps --status running -q postgres); \
		if [ -n "$$dev" ] && [ -n "$$prod" ]; then \
			echo 'Запущены обе базы. Остановите один режим.' >&2; exit 1; \
		elif [ -n "$$dev" ]; then \
			$(MAKE) $(ACTION) COMPOSE='docker compose'; \
		elif [ -n "$$prod" ]; then \
			$(MAKE) $(ACTION) COMPOSE='docker compose -p lrust-prod -f prod-compose.yaml'; \
		else \
			echo 'База не запущена. Выполните make up или make up-dev.' >&2; exit 1; \
		fi

backup:
	@$(MAKE) database-command ACTION=backup-run

backup-run:
	@mkdir -p backups
	@set -eu; \
		dump=$$(mktemp backups/.app.XXXXXX); \
		trap 'rm -f "$$dump"' EXIT; \
		$(COMPOSE) exec -T postgres sh -ec 'exec pg_dump -Fc -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"' > "$$dump"; \
		file="backups/app-$$(date +%Y%m%d-%H%M%S)-$${dump##*.}.dump"; \
		mv "$$dump" "$$file"; \
		printf '%s\n' "$$file"

restore:
	@$(MAKE) database-command ACTION=restore-run

restore-run:
	@bash -eu -c '\
		shopt -s nullglob; \
		backups=(backups/*.dump); \
		if (( $${#backups[@]} == 0 )); then echo "Нет дампов в backups/" >&2; exit 1; fi; \
		PS3="Выберите номер дампа: "; \
		select dump in "$${backups[@]}" "Отмена"; do \
			[[ -n "$$dump" ]] || continue; \
			[[ "$$dump" != "Отмена" ]] || exit 0; \
			read -r -p "Заменить данные из $$dump? Введите yes: " answer; \
			[[ "$$answer" == yes ]] || exit 0; \
			$(COMPOSE) exec -T postgres sh -ec '\''exec pg_restore --clean --if-exists --single-transaction -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"'\'' < "$$dump"; \
			printf "Дамп восстановлен: %s\\n" "$$dump"; \
			break; \
		done'

down:
	@if [ -n "$$(docker compose ps -aq)" ]; then docker compose down; fi
	@if [ -n "$$(docker compose -p lrust-prod -f prod-compose.yaml ps -aq)" ]; then docker compose -p lrust-prod -f prod-compose.yaml down; fi

.PHONY: test
test: .env.testing
	@set -eu; \
		trap 'docker compose -p lrust-tests -f test-compose.yaml down' EXIT; \
		docker compose -p lrust-tests -f test-compose.yaml build tests; \
		docker compose -p lrust-tests -f test-compose.yaml up -d --wait postgres-test; \
		docker compose -p lrust-tests -f test-compose.yaml run --rm --no-deps tests

.env.testing:
	cp -n .env.testing.example .env.testing
