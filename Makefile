.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1979 demo
grafico:
	./bin/ara1979 grafico assets/grafico.svg
serve:
	./bin/ara1979 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1979 grafico /tmp/ara1979-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1979-grafico-check.svg
	./bin/ara1979 demo > /dev/null
	./bin/ara1979 orchard exemplo/apples.json > /dev/null
clean:
	cargo clean
