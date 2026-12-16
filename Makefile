.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara278 demo

grafico: build
	./bin/ara278 grafico assets/grafico.svg

serve: build
	./bin/ara278 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara278 grafico /tmp/grafico-278.svg
	diff assets/grafico.svg /tmp/grafico-278.svg
	./bin/ara278 demo > /dev/null
	./bin/ara278 analisar exemplo/rodada.json > /dev/null

clean:
	cargo clean
