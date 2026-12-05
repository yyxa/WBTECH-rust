SHELL := /bin/bash

.PHONY: l0
l0: l0-pg l0-rust

.PHONY: l0-pg
l0-pg: l0-pg-rebuild l0-pg-start

.PHONY: l0-pg-rebuild
l0-pg-rebuild:
	@cd l0 && \
	docker compose build --force-rm

.PHONY: l0-pg-start
l0-pg-start:
	@cd l0 && \
	docker compose up -d

.PHONY: l0-pg-stop
l0-pg-stop:
	@cd l0 && \
	docker compose stop

.PHONY: l0-pg-logs
l0-pg-logs:
	@cd l0 && \
	docker compose logs -f --tail 100

.PHONY: l0-pg-clear
l0-pg-clear:
	@cd l0 && \
	docker compose kill && \
	docker compose rm -f

.PHONY: l0-rust
l0-rust:
	@cd l0 && \
	cargo run