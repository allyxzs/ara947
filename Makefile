# ARA 947 — Privacidade Diferencial
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara947 demo

grafico: build
	./bin/ara947 grafico assets/grafico.svg

serve: build
	./bin/ara947 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara947 grafico /tmp/ara947-grafico-check.svg
	diff assets/grafico.svg /tmp/ara947-grafico-check.svg
	./bin/ara947 demo > /dev/null
	./bin/ara947 consultar exemplo/consulta.json > /dev/null

clean:
	cargo clean
