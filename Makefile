# ARA 135 — Ensino para Crianças
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara135 demo

serve: build
	./bin/ara135 serve

grafico: build
	./bin/ara135 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara135 grafico /tmp/ara135-grafico-check.svg
	diff assets/grafico.svg /tmp/ara135-grafico-check.svg
	./bin/ara135 demo > /dev/null
	./bin/ara135 conceito exemplo/conceito-exemplo.json > /dev/null

clean:
	cargo clean
