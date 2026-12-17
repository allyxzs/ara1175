.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1175 demo
serve: build
	./bin/ara1175 serve
grafico: build
	./bin/ara1175 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1175 grafico /tmp/ara1175-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1175-grafico-check.svg
	./bin/ara1175 demo > /dev/null
	./bin/ara1175 plan exemplo/dia.json > /dev/null
clean:
	cargo clean
