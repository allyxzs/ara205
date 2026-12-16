# ARA 205 — Escuta Ativa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara205 demo

serve: build
	./bin/ara205 serve

grafico: build
	./bin/ara205 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara205 grafico /tmp/ara205-grafico-check.svg
	diff assets/grafico.svg /tmp/ara205-grafico-check.svg
	./bin/ara205 demo > /dev/null
	./bin/ara205 resumir exemplo/escuta.json > /dev/null

clean:
	cargo clean
